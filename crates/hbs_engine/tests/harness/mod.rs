//! The test harness: a driver that feeds an engine the answers of a port until the run ends, and
//! two ports. The twin port answers from `hbs_sim::World` (description document, section 11:
//! `Call` is `World::invoke`, `WaitUntil` is `World::advance`, `Safe` invokes the stored safe
//! plan's targets, every interval is a point and every value is on the virtual clock), with hooks
//! for the answers a case scripts. The scripted port answers from a list alone. A port may
//! hand over stream messages before it answers what the engine asked (contract 29d, V2: the
//! items race the answer); the driver puts them to the engine first, in order, and counts each
//! stream's last `seq` for the barrier answers. Nothing here is the code under test.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use hbs_bench::{DutProfile, SimModel};
use hbs_catalog::{DeviceType, Registry};
use hbs_engine::{
    CallParts, CallReply, CallSerial, Effect, Engine, EngineError, ExchangeOutcome, Input,
    Observed, OpenedRole, Outstanding, RunConfig, RunEnd, RunTarget, SafeChannelResult,
};
use hbs_plan::RunnablePlan;
use hbs_record::{EventBody, SafePlanLine, StreamRef};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Detail, Name, Nanos, TimeInterval, TimeSpan};
use hbs_sim::{SimRole, TwinReply, World};

/// The deadline the tests configure; every call carries it.
pub const DEADLINE_MS: u64 = 5000;

/// The most inputs one run of a test takes. A run that needs more does not end.
const MOST_INPUTS: usize = 10_000;

pub fn config() -> RunConfig {
    RunConfig {
        target: RunTarget::Simulated,
        session: hbs_engine::SessionShape::SIMULATOR,
        call_deadline_ms: DEADLINE_MS,
    }
}

/// The engine for a plan and declarations that fit.
pub fn engine(plan: RunnablePlan, registry: &Registry, dut: &DutProfile) -> Engine {
    match Engine::new(
        plan,
        Arc::new(registry.clone()),
        Arc::new(dut.clone()),
        config(),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("the engine does not take the plan: {error:?}"),
    }
}

/// `Started` at 0, each role opened with channel `1`, in the order given.
pub fn started(roles: &[&str]) -> Input {
    Input::Started {
        now: Nanos(0),
        opened: roles
            .iter()
            .map(|role| OpenedRole {
                endpoint: "twin".into(),
                role: name(role),
                channels: vec!["1".to_owned()],
                ratings: Vec::new(),
                groups: Vec::new(),
            })
            .collect(),
    }
}

/// What the engine asked of the host, in order, besides the record lines.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    Call(CallParts),
    Store(Name, u64, Vec<SafePlanLine>),
    Safe(Name),
    Wait(Nanos),
    Finished(RunEnd),
    /// A subscription (contract 29d): the stream, the role and the reading or stream name.
    Subscribe(StreamRef, Name, Name),
    /// A barrier on the stream (contract 29d).
    Mark(StreamRef),
}

/// What a port hands over for one thing the engine asked: the stream messages that come first
/// (each an `Input::Stream`), then the answer, unless the port's own answer stands.
#[derive(Default)]
pub struct Feed {
    pub messages: Vec<Input>,
    pub answer: Option<Input>,
}

/// What one run gave.
#[derive(Debug, PartialEq, Eq)]
pub struct Ran {
    /// Every `Effect::Record`, in order.
    pub lines: Vec<EventBody>,
    /// Every `Effect::Capture`, in order: the handle and the line.
    pub captures: Vec<(Name, EventBody)>,
    /// The port's call log: every call the host was given, in order.
    pub calls: Vec<CallParts>,
    pub asked: Vec<Asked>,
    pub end: RunEnd,
}

impl Ran {
    /// The members of the calls, in order.
    pub fn members(&self) -> Vec<&str> {
        self.calls.iter().map(|call| call.member.as_str()).collect()
    }
}

/// A port: the host's answer to each effect that waits.
pub trait Port {
    fn call(&mut self, call: &CallParts, now: Nanos) -> Input;
    fn store(&mut self, role: &Name, revision: u64, entries: &[SafePlanLine], now: Nanos) -> Input;
    fn safe(&mut self, role: &Name, now: Nanos) -> Input;
    fn wait(&mut self, at: Nanos, now: Nanos) -> Input;
    /// The answer to a subscription: `done` at the instant, unless a port says otherwise.
    fn subscribe(&mut self, stream: StreamRef, now: Nanos) -> Input {
        Input::Subscribed {
            stream,
            outcome: ExchangeOutcome::Done,
            at: point(now),
        }
    }
    /// The answer to a barrier: `done` at the instant, numbered with the last message handed
    /// over on the stream (`last`, 0 when none), unless a port says otherwise.
    fn mark(&mut self, stream: StreamRef, last: u64, now: Nanos) -> Input {
        Input::Marked {
            stream,
            outcome: ExchangeOutcome::Done,
            mark_seq: Some(last),
            at: point(now),
        }
    }
    /// The stream messages handed over before the answer to what the engine asked, and an
    /// answer in place of the port's own. None, unless a port says otherwise.
    fn feed(&mut self, _: &Asked, _: Nanos) -> Feed {
        Feed::default()
    }
}

/// Runs the engine from `started` with the answers of `port` until it finishes, and checks the
/// boundary rules on the way (section 4.1): every step is records followed by exactly one effect
/// that waits or ends; calls are numbered from 1 without a gap and carry the configured
/// deadline; a wait asks for a time after the engine clock.
pub fn drive(engine: &mut Engine, started: Input, port: &mut dyn Port) -> Ran {
    drive_probed(engine, started, port, &mut |_, _| Vec::new())
}

/// `drive`, and before each answer goes in, every input `probe` gives for what the engine asked
/// is put to the engine first: each must be refused as unexpected. The run that follows shows
/// whether a refused input left the engine as it was.
pub fn drive_probed(
    engine: &mut Engine,
    started: Input,
    port: &mut dyn Port,
    probe: &mut dyn FnMut(&Asked, Nanos) -> Vec<Input>,
) -> Ran {
    let Input::Started { now, .. } = &started else {
        panic!("a run starts with Started");
    };
    let mut now = *now;
    let mut input = started;
    let mut lines = Vec::new();
    let mut captures = Vec::new();
    let mut calls: Vec<CallParts> = Vec::new();
    let mut asked = Vec::new();
    let mut last_seq: BTreeMap<u32, u64> = BTreeMap::new();
    for _ in 0..MOST_INPUTS {
        assert!(
            !engine.is_finished(),
            "the engine finished before its last effect"
        );
        let effects = match engine.handle(input) {
            Ok(effects) => effects,
            Err(error) => panic!("the engine does not take the port's answer: {error:?}"),
        };
        let mut waiting = None;
        for effect in effects {
            match effect {
                Effect::Record(body) => {
                    assert!(
                        waiting.is_none(),
                        "a record line after the effect that waits"
                    );
                    lines.push(body);
                }
                Effect::Capture { handle, body } => {
                    assert!(waiting.is_none(), "a capture after the effect that waits");
                    captures.push((handle, body));
                }
                other => {
                    assert!(
                        waiting.is_none(),
                        "two effects that wait in one step: {other:?}"
                    );
                    waiting = Some(other);
                }
            }
        }
        let Some(waiting) = waiting else {
            panic!("a step without an effect that waits or ends");
        };
        let this = match waiting {
            Effect::Call { call, deadline_ms } => {
                let parts = call.into_parts();
                if parts
                    .step
                    .as_ref()
                    .is_some_and(|step| step.path.contains(&hbs_schema::ScopeSeg::Teardown))
                {
                    assert!(
                        deadline_ms > 0 && deadline_ms <= DEADLINE_MS,
                        "teardown cannot extend its remaining budget"
                    );
                } else {
                    assert_eq!(
                        deadline_ms, DEADLINE_MS,
                        "only an active teardown budget may shorten a call deadline"
                    );
                }
                let serial = calls.len() as u64 + 1;
                assert_eq!(
                    parts.serial,
                    CallSerial(serial),
                    "calls are numbered from 1"
                );
                calls.push(parts.clone());
                Asked::Call(parts)
            }
            Effect::StoreSafePlan {
                role,
                revision,
                entries,
            } => Asked::Store(role, revision, entries),
            Effect::Safe { role } => Asked::Safe(role),
            Effect::Subscribe {
                stream,
                role,
                reading,
            } => Asked::Subscribe(stream, role, reading),
            Effect::Mark { stream } => Asked::Mark(stream),
            Effect::WaitUntil { at } => {
                assert!(at > now, "a wait for {at:?} at {now:?}");
                Asked::Wait(at)
            }
            Effect::Finished(end) => {
                assert!(engine.is_finished(), "Finished without is_finished");
                asked.push(Asked::Finished(end));
                return Ran {
                    lines,
                    captures,
                    calls,
                    asked,
                    end,
                };
            }
            other => panic!("an effect the harness does not know: {other:?}"),
        };
        let feed = port.feed(&this, now);
        for message in feed.messages {
            if let Input::Stream { stream, batch, at } = &message {
                last_seq.insert(stream.0, batch.seq);
                now = *at;
            }
            let effects = match engine.handle(message) {
                Ok(effects) => effects,
                Err(error) => panic!("the engine does not take a stream message: {error:?}"),
            };
            for effect in effects {
                match effect {
                    Effect::Record(body) => lines.push(body),
                    Effect::Capture { handle, body } => captures.push((handle, body)),
                    other => panic!("a stream message gave an effect that waits: {other:?}"),
                }
            }
        }
        let answer = match feed.answer {
            Some(answer) => answer,
            None => match &this {
                Asked::Call(parts) => port.call(parts, now),
                Asked::Store(role, revision, entries) => port.store(role, *revision, entries, now),
                Asked::Safe(role) => port.safe(role, now),
                Asked::Subscribe(stream, ..) => port.subscribe(*stream, now),
                Asked::Mark(stream) => {
                    let last = last_seq.get(&stream.0).copied().unwrap_or(0);
                    port.mark(*stream, last, now)
                }
                Asked::Wait(at) => port.wait(*at, now),
                Asked::Finished(_) => panic!("nothing answers Finished"),
            },
        };
        asked.push(this);
        input = answer;
        if let Some(last) = asked.last() {
            for wrong in probe(last, now) {
                let shown = format!("{wrong:?}");
                match engine.handle(wrong) {
                    Err(EngineError::UnexpectedInput { .. }) => {}
                    other => panic!("the engine takes {shown} after {last:?}: {other:?}"),
                }
            }
        }
        now = time_of(&input, now);
    }
    panic!("the run did not end within {MOST_INPUTS} inputs");
}

/// The engine clock after an input.
pub fn time_of(input: &Input, now: Nanos) -> Nanos {
    match input {
        Input::Started { now, .. }
        | Input::TimeReached { now }
        | Input::PortLost { now, .. }
        | Input::Person { now, .. } => *now,
        Input::Reply { at, .. }
        | Input::SafeResult { at, .. }
        | Input::Subscribed { at, .. }
        | Input::Marked { at, .. } => at.end,
        Input::Stream { at, .. } => *at,
        _ => now,
    }
}

/// The point interval of the twin port.
pub fn point(at: Nanos) -> TimeSpan {
    TimeSpan { start: at, end: at }
}

/// A value as the twin port reports it: at the instant, on the virtual clock.
pub fn observed(
    field: &str,
    value: hbs_schema::Value,
    origin: hbs_schema::Origin,
    at: Nanos,
) -> Observed {
    Observed {
        name: name(field),
        value,
        origin,
        t: TimeInterval {
            earliest: Some(at),
            latest: at,
        },
        clock: ClockName::Virtual,
    }
}

pub fn detail(kind: &str, text: Option<&str>) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    }
}

/// What a hook does with a call of the twin port.
pub enum Hooked {
    /// The twin answers at once.
    Twin,
    /// The twin answers, and the host learns the result at this time.
    Late(u64),
    /// This input answers in place of the twin; the twin is not called.
    Instead(Input),
}

type CallHook = Box<dyn FnMut(&CallParts, Nanos) -> Hooked>;
type RoleHook = Box<dyn FnMut(&Name, Nanos) -> Option<Input>>;
type WaitHook = Box<dyn FnMut(Nanos, Nanos) -> Option<Input>>;
type SubscribeHook = Box<dyn FnMut(StreamRef, Nanos) -> Input>;
type MarkHook = Box<dyn FnMut(StreamRef, u64, Nanos) -> Input>;
type FeedHook = Box<dyn FnMut(&Asked, Nanos) -> Feed>;

/// The twin port.
pub struct Twin {
    world: World,
    plans: Vec<(Name, Vec<SafePlanLine>)>,
    on_call: Option<CallHook>,
    on_store: Option<RoleHook>,
    on_safe: Option<RoleHook>,
    on_wait: Option<WaitHook>,
    on_subscribe: Option<SubscribeHook>,
    on_mark: Option<MarkHook>,
    on_feed: Option<FeedHook>,
}

impl Twin {
    /// The twins of the profile's roles, each of the registry's type of the role's type name,
    /// joined by the model.
    pub fn new(registry: &Registry, dut: &DutProfile, model: Option<&SimModel>) -> Twin {
        let kinds: Vec<&DeviceType> = dut
            .roles
            .iter()
            .map(|role| {
                let found = registry
                    .types()
                    .iter()
                    .find(|kind| kind.id.name == role.type_name);
                found.unwrap_or_else(|| panic!("no type for the role {:?}", role.name))
            })
            .collect();
        let roles: Vec<SimRole<'_>> = dut
            .roles
            .iter()
            .zip(&kinds)
            .map(|(role, kind)| SimRole {
                role: &role.name,
                device_type: kind,
            })
            .collect();
        let world = match World::new(&roles, model, registry.units()) {
            Ok(world) => world,
            Err(error) => panic!("the twins do not build: {error:?}"),
        };
        Twin {
            world,
            plans: Vec::new(),
            on_call: None,
            on_store: None,
            on_safe: None,
            on_wait: None,
            on_subscribe: None,
            on_mark: None,
            on_feed: None,
        }
    }

    /// Lets the hook answer calls, or delay the twin's answer.
    pub fn on_call(mut self, hook: impl FnMut(&CallParts, Nanos) -> Hooked + 'static) -> Twin {
        self.on_call = Some(Box::new(hook));
        self
    }

    pub fn on_store(mut self, hook: impl FnMut(&Name, Nanos) -> Option<Input> + 'static) -> Twin {
        self.on_store = Some(Box::new(hook));
        self
    }

    pub fn on_safe(mut self, hook: impl FnMut(&Name, Nanos) -> Option<Input> + 'static) -> Twin {
        self.on_safe = Some(Box::new(hook));
        self
    }

    /// What the twin of `role` reports when it is opened (its groups and its ratings), with
    /// the channels given.
    pub fn opened(&self, role: &str, channels: &[&str]) -> OpenedRole {
        match self.world.opened(&name(role)) {
            Ok(opened) => OpenedRole {
                endpoint: "twin".into(),
                role: name(role),
                channels: channels
                    .iter()
                    .map(|channel| (*channel).to_owned())
                    .collect(),
                ratings: opened.rating,
                groups: opened.groups,
            },
            Err(error) => panic!("the twin of {role} does not open: {error:?}"),
        }
    }

    /// Lets the hook answer subscriptions; without it every subscription is `done`.
    pub fn on_subscribe(mut self, hook: impl FnMut(StreamRef, Nanos) -> Input + 'static) -> Twin {
        self.on_subscribe = Some(Box::new(hook));
        self
    }

    pub fn on_wait(mut self, hook: impl FnMut(Nanos, Nanos) -> Option<Input> + 'static) -> Twin {
        self.on_wait = Some(Box::new(hook));
        self
    }

    /// Lets the hook answer barriers; without it every barrier is `done`, numbered with the
    /// last message handed over on its stream.
    pub fn on_mark(mut self, hook: impl FnMut(StreamRef, u64, Nanos) -> Input + 'static) -> Twin {
        self.on_mark = Some(Box::new(hook));
        self
    }

    /// Lets the hook hand over stream messages before an answer, and give that answer.
    pub fn on_feed(mut self, hook: impl FnMut(&Asked, Nanos) -> Feed + 'static) -> Twin {
        self.on_feed = Some(Box::new(hook));
        self
    }

    /// The world follows the engine clock: an answer that came late moved it.
    fn follow(&mut self, now: Nanos) {
        if self.world.now() < now
            && let Err(error) = self.world.advance(now)
        {
            panic!("the twins do not reach {now:?}: {error:?}");
        }
    }
}

impl Port for Twin {
    fn call(&mut self, call: &CallParts, now: Nanos) -> Input {
        self.follow(now);
        let hooked = match self.on_call.as_mut() {
            Some(hook) => hook(call, now),
            None => Hooked::Twin,
        };
        let end = match hooked {
            Hooked::Twin => now,
            Hooked::Late(end) => Nanos(end),
            Hooked::Instead(answer) => return answer,
        };
        let reply = match self.world.invoke(&call.role, &call.member, &call.args) {
            Ok(TwinReply::Done { values }) => CallReply::Done {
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
        Input::Reply {
            serial: call.serial,
            reply,
            at: TimeSpan { start: now, end },
        }
    }

    fn store(&mut self, role: &Name, revision: u64, entries: &[SafePlanLine], now: Nanos) -> Input {
        if let Some(answer) = self.on_store.as_mut().and_then(|hook| hook(role, now)) {
            return answer;
        }
        self.plans.push((role.clone(), entries.to_vec()));
        Input::SafePlanResult {
            role: role.clone(),
            revision,
            outcome: ExchangeOutcome::Done,
        }
    }

    fn safe(&mut self, role: &Name, now: Nanos) -> Input {
        self.follow(now);
        if let Some(answer) = self.on_safe.as_mut().and_then(|hook| hook(role, now)) {
            return answer;
        }
        let entries = self
            .plans
            .iter()
            .find(|(stored, _)| stored == role)
            .map(|(_, entries)| entries.clone())
            .unwrap_or_default();
        let mut channels = Vec::new();
        for entry in entries {
            let answer = self.world.invoke(role, &entry.target, &[]);
            let commanded = matches!(answer, Ok(TwinReply::Done { .. }));
            channels.push(SafeChannelResult {
                channel: entry.channel,
                commanded: Some(commanded),
            });
        }
        Input::SafeResult {
            sessions: Vec::new(),
            role: role.clone(),
            outcome: ExchangeOutcome::Done,
            channels,
            at: point(now),
        }
    }

    fn wait(&mut self, at: Nanos, now: Nanos) -> Input {
        self.follow(now);
        if let Some(answer) = self.on_wait.as_mut().and_then(|hook| hook(at, now)) {
            return answer;
        }
        match self.world.advance(at) {
            Ok(reached) => Input::TimeReached { now: reached },
            Err(error) => panic!("the twins do not reach {at:?}: {error:?}"),
        }
    }

    fn subscribe(&mut self, stream: StreamRef, now: Nanos) -> Input {
        match self.on_subscribe.as_mut() {
            Some(hook) => hook(stream, now),
            None => Input::Subscribed {
                stream,
                outcome: ExchangeOutcome::Done,
                at: point(now),
            },
        }
    }

    fn mark(&mut self, stream: StreamRef, last: u64, now: Nanos) -> Input {
        match self.on_mark.as_mut() {
            Some(hook) => hook(stream, last, now),
            None => Input::Marked {
                stream,
                outcome: ExchangeOutcome::Done,
                mark_seq: Some(last),
                at: point(now),
            },
        }
    }

    fn feed(&mut self, asked: &Asked, now: Nanos) -> Feed {
        match self.on_feed.as_mut() {
            Some(hook) => hook(asked, now),
            None => Feed::default(),
        }
    }
}

/// One answer of the scripted port.
pub enum Step {
    Store(ExchangeOutcome),
    /// The answer to a call of `member`, known at `end` (the engine clock when `None`).
    Reply {
        member: &'static str,
        reply: CallReply,
        end: Option<u64>,
    },
    Safe {
        outcome: ExchangeOutcome,
        channels: Vec<SafeChannelResult>,
    },
    /// The port is lost in place of the answer to whatever is outstanding.
    Lost {
        detail: Detail,
        outstanding: Outstanding,
    },
}

/// A port that answers from a list, in order, and checks that each answer meets the effect it
/// was written for.
pub struct Scripted {
    steps: VecDeque<Step>,
}

impl Scripted {
    pub fn new(steps: Vec<Step>) -> Scripted {
        Scripted {
            steps: steps.into(),
        }
    }

    /// Whether every answer was given.
    pub fn used_up(&self) -> bool {
        self.steps.is_empty()
    }

    fn next(&mut self) -> Step {
        match self.steps.pop_front() {
            Some(step) => step,
            None => panic!("the script has no answer left"),
        }
    }

    fn lost(detail: Detail, outstanding: Outstanding, now: Nanos) -> Input {
        Input::PortLost {
            detail,
            now,
            outstanding,
        }
    }
}

impl Port for Scripted {
    fn call(&mut self, call: &CallParts, now: Nanos) -> Input {
        match self.next() {
            Step::Reply { member, reply, end } => {
                assert_eq!(call.member.as_str(), member, "the call the script answers");
                Input::Reply {
                    serial: call.serial,
                    reply,
                    at: TimeSpan {
                        start: now,
                        end: Nanos(end.unwrap_or(now.0)),
                    },
                }
            }
            Step::Lost {
                detail,
                outstanding,
            } => Scripted::lost(detail, outstanding, now),
            _ => panic!("the script does not answer the call {:?}", call.member),
        }
    }

    fn store(&mut self, role: &Name, revision: u64, _: &[SafePlanLine], now: Nanos) -> Input {
        match self.next() {
            Step::Store(outcome) => Input::SafePlanResult {
                role: role.clone(),
                revision,
                outcome,
            },
            Step::Lost {
                detail,
                outstanding,
            } => Scripted::lost(detail, outstanding, now),
            _ => panic!("the script does not answer the safe plan of {role:?}"),
        }
    }

    fn safe(&mut self, role: &Name, now: Nanos) -> Input {
        match self.next() {
            Step::Safe { outcome, channels } => Input::SafeResult {
                sessions: Vec::new(),
                role: role.clone(),
                outcome,
                channels,
                at: point(now),
            },
            Step::Lost {
                detail,
                outstanding,
            } => Scripted::lost(detail, outstanding, now),
            _ => panic!("the script does not answer the safe request of {role:?}"),
        }
    }

    fn wait(&mut self, at: Nanos, now: Nanos) -> Input {
        match self.next() {
            Step::Lost {
                detail,
                outstanding,
            } => Scripted::lost(detail, outstanding, now),
            _ => panic!("the script does not answer the wait for {at:?}"),
        }
    }
}
