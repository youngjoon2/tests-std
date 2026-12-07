//! The state of one session and the answer to each request (`hbs_sim.md` sections 21, 21.2 and
//! 22).
//!
//! The state is the world (with its clock), the table of open devices (device id to role and
//! the one channel its open answer named), the safe plan stored for each device and the sessions
//! started on it ([`device_sessions`]), the number of the next device, and the subscriptions with
//! their credit, their last `seq` and the items the request being answered produced
//! ([`crate::stream`]). A request is answered with a result or with an error object, after the
//! `device.session_event` and `device.event` messages it produced (V7, V2); an error answer
//! changes none of these and has no message before it.
//!
//! The checks are made in the order of section 22: the shape of the request and the device
//! (refused), then the conditions of `unsupported` and `out_of_range`, then the arguments of
//! `device.invoke` (refused), and the world last. A method that is not a request from the host
//! (`Method::kind`, `Method::direction`), in a bundle or outside all, is `unsupported`
//! without its `params` being read (21.2, H26).
//!
//! The world's events are taken after the world is built and after every call of the world:
//! each `device.invoke`, each entry of `device.safe`, each change instant of `sim.advance`
//! (21.2, H30). Every `sim.advance` goes from change instant to change instant, whether or not
//! a subscription is live, so the world's event queue holds at most what one call or one change
//! instant produces, and whether time can pass does not depend on who listens (S2-C decisions
//! 48 item 1). Each event becomes an item of every live subscription that receives its reading,
//! or is dropped when none does (B5). A `sim.advance` stops early at the first change instant
//! that gave a live subscription an item (V3) or at which a session ended by itself (V8).
//!
//! `device.safe` answers for each entry of the plan: an entry the world did not carry out, also
//! for an event overflow, is not commanded and carries its reason; the entries before it
//! stay done (S2-C decisions 48 item 3). The reason is carried in its channel entry (30.4).
//! An answer that cannot be written once the world has
//! changed ends the session (H51): an error answer would say that nothing changed.
//!
//! The open answer carries what the twin declares (`World::opened`): its groups, its ratings
//! written by `ratings_to_wire`, and its one channel, `1` for a type with channels and the
//! endpoint id `twin` for one without (S2-C decisions 34 item 1, H39). A rating refusal of the
//! twin (`OutsideRating`) is the device's refusal, `outcome` `rejected` (H40).

mod device_sessions;
mod eof;

use hbs_catalog::{DeviceType, Param, ReadingClass};
use hbs_rpc::RawValue;
use hbs_schema::language::LocalizedText;
use hbs_schema::{
    ClockName, Name, Nanos, Origin, TimeInterval, UnitTable, Value, ValueType, human_text,
};
use hbs_sim::session::{SessionError, TwinAggregateReply};
use hbs_sim::{FaultKind, FaultPlan, SimError, TwinReply, TwinValue, World};
use hbs_wire::device::{
    Body, Cancel, Close, Credit, DeviceOpen, DeviceOpened, Direction, Empty, Endpoint, ErrorData,
    ErrorKind, ErrorObject, Initialize, Initialized, Invoke, Invoked, Mark, Marked, MessageKind,
    Method, OpenMode, Outcome, PeerInfo, Safe, SafeChannel, SafeDone, SafePlan, SafePlanStored,
    SafeReason, SafeReasonKind, SimAdvance, SimAdvanced, Subscribe, Subscribed, ValueOut,
    arg_from_wire, ratings_to_wire, value_out_to_wire,
};
use hbs_wire::session::{ArgSlot, Basis, SafeSession};
use hbs_wire::{Known, PROTOCOL, RawJson};
use std::collections::BTreeMap;

use device_sessions::{DeviceSession, LiveSession};

use crate::stream::{NewSubscription, Outgoing, Streams};
use crate::text;

/// `adapter.name` of the answer to `initialize` (OD-40).
const ADAPTER_NAME: &str = "hbs-sim";

/// `adapter.version`: the package version of this build (H12). The reference transcripts
/// mask it.
const ADAPTER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The driver every `device.open` of a simulation session names (OD-5).
const DRIVER: &str = "sim";

/// The one endpoint of every opened device; also the name of the one channel of a device whose
/// type has no channels (S2-C decisions 34 item 1).
const ENDPOINT: &str = "twin";

/// The most change instants one `sim.advance` passes in its steps (`hbs_sim.md` 21.2 step 3,
/// H29). One more before `to_ns` is refused `rejected`, and the world, the time and the
/// subscriptions are as they were before that `sim.advance`.
///
/// Why a bound: each step is its own `World::advance` to one change instant, so the world's own
/// bound on the change instants of one advance (`hbs_sim.md` 6.3) starts again at every step
/// and does not bound the advance as a whole. Without this one, a model whose rule re-arms
/// itself every nanosecond would keep the host stepping for hours, and `hbs.exe` waits for the
/// answer of a `sim.advance` only `sim_reply` (`hbs_cli.md` 5), relying on it to come at once.
///
/// Why 10 000: the world's bound on one advance is 10 000 change instants now (`hbs_sim.md`
/// 10), and it is the bound a stage-1 session met when its advance was one `World::advance`:
/// so a session without a subscription refuses the same advances as in stage 1 (guarantee 8;
/// only the `detail` differs, which is not part of the contract). A step does the work of one
/// change instant of an advance and one `next_event_time` besides, so an advance in steps is
/// bounded by about the work of one advance the world takes, and its answer comes as soon as
/// the stage-1 answer that `sim_reply` was set for.
const MAX_ADVANCE_STEPS: u32 = hbs_sim::MAX_ACTIVATIONS;

/// One role of the DUT profile and the type its twin is built from.
pub struct SessionRole {
    pub name: Name,
    pub device_type: DeviceType,
}

/// An open device: the role it was opened for, the one channel its open answer named, its
/// stored safe plan and its sessions.
struct OpenDevice {
    ordinal: u64,
    /// Index into [`Session::roles`].
    role: usize,
    /// `1`, or `twin` for a type without channels.
    channel: String,
    plan: Option<StoredPlan>,
    /// Every session started on it, by the id the host gave it.
    sessions: BTreeMap<String, DeviceSession>,
}

/// A stored safe plan: its revision and, per entry in order, the verb that reaches the safe
/// state or the session to stop. Every entry is endpoint `twin` on the device's channel; delays order virtual calls.
struct StoredPlan {
    revision: u64,
    entries: Vec<StoredEntry>,
}

#[derive(Clone)]
struct StoredEntry {
    target: Target,
    delay_ms: u64,
    /// Retained as declared; a virtual call completes immediately (29.3).
    _grace_ms: u64,
}

#[derive(Clone)]
enum Target {
    /// A verb of the type, called without arguments.
    Verb(Name),
    /// The session with this id, started or not.
    Session(String),
}

/// The winning host fault of one request (decision 33), in increasing precedence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HostFault {
    #[default]
    None,
    LateReply,
    NoReply,
    Exit(u8),
}

impl HostFault {
    fn add(&mut self, fault: Option<&FaultKind>) {
        match fault {
            Some(FaultKind::Exit { code }) => *self = Self::Exit(*code),
            Some(FaultKind::NoReply) if !matches!(self, Self::Exit(_)) => *self = Self::NoReply,
            Some(FaultKind::LateReply) if *self == Self::None => *self = Self::LateReply,
            _ => {}
        }
    }
}

/// Why a request gets an error answer instead of its result (`hbs_sim.md` section 22), or no
/// answer at all.
enum Refusal {
    Unsupported,
    /// `unsupported` with the reason: the subscription of a derived event reading, which no
    /// twin produces (S2-C decisions 48 item 4, H50). The text is not part of the contract and
    /// it is never empty. A pair; the answer carries its English ([`text::on_wire`]).
    UnsupportedBecause(LocalizedText),
    OutOfRange,
    /// Every other refusal. The text says what was not taken; it is not part of the contract
    /// and it is never empty. A pair; the answer carries its English ([`text::on_wire`]).
    Rejected(LocalizedText),
    /// The session cannot go on after the world has changed: an item or a message has no wire
    /// form (H32), or the answer cannot be written (H51). No answer is written; serving ends as
    /// a broken transport.
    Broken(LocalizedText),
}

/// The answer to one request.
pub enum Answer {
    /// The `result` body.
    Result(Box<RawValue>),
    /// The `error` body.
    Error(Box<RawValue>),
}

/// The answer to one request, the messages to send before it, its winning host fault,
/// and whether the session ends once it is written (`shutdown`).
pub struct Reply {
    /// The messages the request produced, in their order: the `device.session_event`s (V7), then
    /// the `device.event`s (V2), each of which costs one credit of its subscription.
    pub messages: Vec<Outgoing>,
    /// The host fault selected from all world calls of this request (decision 33).
    pub fault: HostFault,
    pub answer: Answer,
    pub ends_session: bool,
}

/// The session cannot go on: no answer can be written (section 23, exit code 1).
pub struct Broken(pub LocalizedText);

/// The state of one session (`hbs_sim.md` sections 21 and 21.2).
pub struct Session {
    world: World,
    /// The roles of the DUT profile, in profile order.
    roles: Vec<SessionRole>,
    units: UnitTable,
    /// The registry digest as 64 hex digits (`manifest_sha256`).
    manifest: String,
    devices: BTreeMap<String, OpenDevice>,
    /// Per role: whether it was opened in this session. A role is opened once (H5).
    opened: Vec<bool>,
    /// `k` of the next device id `d<k>`.
    next_device: u64,
    streams: Streams,
    /// The sessions that may still send their event, in the order they were started.
    live_sessions: Vec<LiveSession>,
    /// The winning host fault of the request being answered.
    fault: HostFault,
}

impl Session {
    /// A session on a world just built. The events the world produced while it was built (the
    /// choice at time 0) are taken and dropped: nothing is subscribed yet (B5, 21.2).
    pub fn new(
        mut world: World,
        roles: Vec<SessionRole>,
        units: UnitTable,
        manifest: String,
    ) -> Session {
        world.take_events(world.pending_events());
        let opened = vec![false; roles.len()];
        Session {
            world,
            roles,
            units,
            manifest,
            devices: BTreeMap::new(),
            opened,
            next_device: 1,
            streams: Streams::new(),
            live_sessions: Vec::new(),
            fault: HostFault::None,
        }
    }

    /// The answer to the request `method` with `params`, after the messages it produced. `Err`
    /// when the session cannot go on: a message or the error object itself cannot be written,
    /// or the answer cannot be written once the world has changed.
    pub fn answer(&mut self, method: &str, params: Option<&RawValue>) -> Result<Reply, Broken> {
        self.fault = HostFault::None;
        let Some(method) = Method::parse(method).filter(|method| {
            method.kind() == MessageKind::Request && method.direction() == Direction::HostToAdapter
        }) else {
            return error_reply(Refusal::Unsupported);
        };
        let handled = self.handle(method, params);
        if matches!(self.fault, HostFault::Exit(_)) {
            self.streams.discard_pending();
            return Ok(Reply {
                messages: Vec::new(),
                fault: self.fault,
                answer: Answer::Result(
                    Empty {}
                        .encode()
                        .map_err(|error| Broken(text::wire_error(&error)))?,
                ),
                ends_session: false,
            });
        }
        match handled {
            Ok(body) => {
                // All of them are of one instant: a call moves no time, and an advance stops at
                // the first instant that has one. Of an instant the sessions' come first (V7).
                let mut messages = self.session_events().map_err(Broken)?;
                messages.extend(self.streams.messages().map_err(Broken)?);
                Ok(Reply {
                    messages,
                    fault: self.fault,
                    answer: Answer::Result(body),
                    ends_session: method == Method::Shutdown,
                })
            }
            Err(Refusal::Broken(detail)) => Err(Broken(detail)),
            // A refused call leaves the world as it was (`hbs_sim.md` 9, guarantee 5), so it
            // produced no item; one would have to go before the answer (V2), which an error
            // answer may not have. The session does not hide it.
            Err(_) if self.streams.has_pending() => {
                let method = method.as_str();
                Err(Broken(human_text!(
                    "a refused {method} produced events",
                    "거부한 요청 {method}에서 사건이 나옴"
                )))
            }
            Err(refusal) => {
                let mut reply = error_reply(refusal)?;
                reply.fault = self.fault;
                Ok(reply)
            }
        }
    }

    pub fn with_faults(mut self, plan: FaultPlan) -> Result<Self, SimError> {
        self.world = self.world.with_faults(plan)?;
        Ok(self)
    }

    pub fn cancel(&mut self, params: Option<&RawValue>) -> Result<(), LocalizedText> {
        let _: Cancel = read_body(params)?;
        Ok(())
    }

    /// Takes one credit of the subscription at `index` for a message (B6). False when it has
    /// none: the message waits for `device.credit` (V4).
    pub fn take_credit(&mut self, index: usize) -> bool {
        self.streams.take_credit(index)
    }

    /// The notification `device.credit` (21.2): adds its credit to its live subscription. `Err`
    /// says why it was not taken (params that do not read, a member this version does not
    /// know, a subscription that is not live, a sum above `u64`); then nothing changed (H25).
    pub fn credit(&mut self, params: Option<&RawValue>) -> Result<(), LocalizedText> {
        let request: Credit = read_body(params)?;
        self.streams
            .add_credit(&request.subscription, request.credit)
    }

    fn handle(
        &mut self,
        method: Method,
        params: Option<&RawValue>,
    ) -> Result<Box<RawValue>, Refusal> {
        match method {
            Method::Initialize => self.initialize(read(params)?),
            Method::DeviceOpen => self.open(read(params)?),
            Method::DeviceSafePlan => self.safe_plan(read(params)?),
            Method::DeviceInvoke => self.invoke(read(params)?),
            Method::DeviceSafe => self.safe(read(params)?),
            Method::DeviceClose => self.close(read(params)?),
            Method::Shutdown => {
                let Empty {} = read(params)?;
                encode(&Empty {})
            }
            Method::SimAdvance => self.advance(read(params)?),
            Method::DeviceSubscribe => self.subscribe(read(params)?),
            Method::DeviceMark => self.mark(read(params)?),
            Method::DeviceSessionStart => self.session_start(read(params)?),
            Method::DeviceSessionUpdate => self.session_update(read(params)?),
            Method::DeviceSessionRead => self.session_read(read(params)?),
            Method::DeviceSessionStop => self.session_stop(read(params)?),
            // Not requests from the host; `answer` refuses them before this.
            Method::DeviceCredit
            | Method::DeviceEvent
            | Method::Log
            | Method::DeviceCancel
            | Method::DeviceKick
            | Method::DeviceHealth
            | Method::TunnelWrite
            | Method::TunnelRead
            | Method::DriverDiscover
            | Method::DeviceSessionEvent => Err(Refusal::Unsupported),
        }
    }

    /// `initialize`: protocol 1 and the registry digest of this session. `host` is not looked
    /// at. Nothing changes.
    fn initialize(&self, request: Initialize) -> Result<Box<RawValue>, Refusal> {
        if request.protocol != PROTOCOL {
            let given = request.protocol;
            return Err(rejected(human_text!(
                "protocol {given} is not protocol {PROTOCOL}",
                "받지 않는 프로토콜 {given}: 이 호스트의 프로토콜은 {PROTOCOL}"
            )));
        }
        if request.manifest_sha256 != self.manifest {
            let (given, own) = (&request.manifest_sha256, &self.manifest);
            return Err(rejected(human_text!(
                "the registry digest {given} is not the digest of this session's type files, {own}",
                "이 세션의 타입 파일과 다른 레지스트리 다이제스트 {given}, 이 세션의 다이제스트 {own}"
            )));
        }
        encode(&Initialized {
            eof_deadline_ms: None,
            latency_bound_ms: None,
            protocol: PROTOCOL,
            adapter: PeerInfo {
                name: ADAPTER_NAME.to_owned(),
                version: ADAPTER_VERSION.to_owned(),
            },
            manifest_sha256: self.manifest.clone(),
        })
    }

    /// `device.open`: a role of the profile not opened before, with the values of a simulation
    /// session. `deadline_ms` is not looked at. The endpoint carries what the twin declares
    /// (21.2).
    fn open(&mut self, request: DeviceOpen) -> Result<Box<RawValue>, Refusal> {
        let Some(role) = self
            .roles
            .iter()
            .position(|role| role.name.as_str() == request.instance)
        else {
            let instance = &request.instance;
            return Err(rejected(human_text!(
                "instance {instance} is not a role of the DUT profile",
                "DUT 프로필의 역할이 아닌 인스턴스: {instance}"
            )));
        };
        if self.opened[role] {
            let instance = &request.instance;
            return Err(rejected(human_text!(
                "role {instance} was already opened in this session",
                "이 세션에서 이미 연 역할: {instance}"
            )));
        }
        if request.driver != DRIVER {
            let driver = &request.driver;
            return Err(rejected(human_text!(
                "driver {driver} is not the simulator's driver {DRIVER}",
                "받지 않는 드라이버 {driver}: 시뮬레이터의 드라이버는 {DRIVER}"
            )));
        }
        let address = format!("{DRIVER}:{}", request.instance);
        if request.address != address {
            let given = &request.address;
            return Err(rejected(human_text!(
                "address {given} is not {address}",
                "받지 않는 주소 {given}: 기대한 주소는 {address}"
            )));
        }
        if !is_empty_object(&request.settings) {
            return Err(rejected(human_text!(
                "settings are not the empty object",
                "`settings` 값이 빈 객체가 아님"
            )));
        }
        if request.mode != Known::Known(OpenMode::Normal) {
            let (given, normal) = (
                spelling(&request.mode, OpenMode::as_str),
                OpenMode::Normal.as_str(),
            );
            return Err(rejected(human_text!(
                "mode {given} is not {normal}",
                "받지 않는 모드 {given}: 기대한 모드는 {normal}"
            )));
        }
        if request.unit.is_some() {
            return Err(rejected(human_text!(
                "a unit is given; a simulated role has none",
                "`unit` 값이 있음(시뮬레이션하는 역할에는 없음)"
            )));
        }
        if request.target.is_some() {
            return Err(rejected(human_text!(
                "a target is given; a simulated role has none",
                "`target` 값이 있음(시뮬레이션하는 역할에는 없음)"
            )));
        }
        let Some(after) = self.next_device.checked_add(1) else {
            return Err(rejected(human_text!(
                "no device number is left",
                "남은 장치 번호 없음"
            )));
        };
        let device = format!("d{}", self.next_device);
        let session_role = &self.roles[role];
        let declared = self.world.opened(&session_role.name).map_err(|error| {
            rejected(human_text!(
                |lang| "the world has no open answer for role {}: {}",
                "세계에 역할 {}의 열기 답 없음: {}",
                session_role.name.as_str(),
                text::sim_error(&error).text(lang)
            ))
        })?;
        let ratings = ratings_to_wire(&declared.rating).map_err(|error| {
            rejected(human_text!(
                |lang| "the ratings the twin of role {} declares cannot be written: {}",
                "역할 {}의 쌍둥이가 선언한 정격을 쓸 수 없음: {}",
                session_role.name.as_str(),
                text::wire_error(&error).text(lang)
            ))
        })?;
        // The one channel of a type without channels is named by the endpoint id (H39); the
        // world names none for such a type.
        let channels = if session_role.device_type.per_channel {
            declared.channels
        } else {
            vec![ENDPOINT.to_owned()]
        };
        let [channel] = channels.as_slice() else {
            let (role, count) = (session_role.name.as_str(), channels.len());
            return Err(rejected(human_text!(
                "the twin of role {role} names {count} channels; a simulated device has one",
                "역할 {role}의 쌍둥이가 채널 {count}개를 적음(시뮬레이션 장치의 채널은 하나)"
            )));
        };
        let channel = channel.clone();
        let opened = DeviceOpened {
            received: None,
            control_lines: None,
            device: device.clone(),
            identity: None,
            endpoints: vec![Endpoint {
                id: ENDPOINT.to_owned(),
                type_id: session_role.device_type.id.to_string(),
                groups: declared
                    .groups
                    .iter()
                    .map(|group| group.as_str().to_owned())
                    .collect(),
                channels,
                ratings,
            }],
            sent: Vec::new(),
        };
        let body = encode(&opened)?;
        self.next_device = after;
        self.opened[role] = true;
        self.devices.insert(
            device,
            OpenDevice {
                ordinal: after - 1,
                role,
                channel,
                plan: None,
                sessions: BTreeMap::new(),
            },
        );
        Ok(body)
    }

    /// `device.safe_plan`: replaces the device's plan. Every entry is endpoint `twin`, the
    /// device's channel, a verb of the type, and any u64 delay and grace. The target of a session
    /// entry is a session the type declares; its id need not be started yet. A stored plan is
    /// replaced only by a higher revision (`out_of_range` otherwise).
    fn safe_plan(&mut self, request: SafePlan) -> Result<Box<RawValue>, Refusal> {
        let Some(device) = self.devices.get_mut(&request.device) else {
            return Err(not_open(&request.device));
        };
        let device_type = &self.roles[device.role].device_type;
        let mut entries = Vec::with_capacity(request.plan.len());
        for (index, entry) in request.plan.iter().enumerate() {
            let place = index + 1;
            if entry.endpoint != ENDPOINT {
                let given = &entry.endpoint;
                return Err(rejected(human_text!(
                    "plan entry {place}: endpoint {given} is not {ENDPOINT}",
                    "계획 항목 {place}: 받지 않는 끝점 {given}, 기대한 끝점은 {ENDPOINT}"
                )));
            }
            if entry.channel != device.channel {
                let (given, own, id) = (&entry.channel, &device.channel, &request.device);
                return Err(rejected(human_text!(
                    "plan entry {place}: channel {given} is not {own}, the channel of device {id}",
                    "계획 항목 {place}: 받지 않는 채널 {given}, 장치 {id}의 채널은 {own}"
                )));
            }
            let name = Name::new(&entry.target);
            let (target, kind, kind_korean) = match &entry.session_id {
                Some(id) => (
                    name.filter(|name| device_type.session(name).is_some())
                        .map(|_| Target::Session(id.clone())),
                    "session",
                    "세션이",
                ),
                None => (
                    name.filter(|name| device_type.verb(name).is_some())
                        .map(Target::Verb),
                    "verb",
                    "동작이",
                ),
            };
            let Some(target) = target else {
                let (target, type_id) = (&entry.target, &device_type.id);
                return Err(rejected(human_text!(
                    "plan entry {place}: {target} is not a {kind} of {type_id}",
                    "계획 항목 {place}: {type_id}의 {kind_korean} 아닌 이름 {target}"
                )));
            };
            entries.push(StoredEntry {
                target,
                delay_ms: entry.delay_ms,
                _grace_ms: entry.grace_ms,
            });
        }
        if let Some(stored) = &device.plan
            && request.revision <= stored.revision
        {
            return Err(Refusal::OutOfRange);
        }
        let body = encode(&SafePlanStored {
            stored: request.revision,
        })?;
        device.plan = Some(StoredPlan {
            revision: request.revision,
            entries,
        });
        Ok(body)
    }

    /// `device.invoke` (`hbs_sim.md` 21.1, 21.2). `call` and `deadline_ms` are not looked at.
    /// The items a verb produced go before its answer (V2).
    fn invoke(&mut self, request: Invoke) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        if request.endpoint != ENDPOINT {
            return Err(wrong_endpoint(&request.endpoint));
        }
        check_channel(request.channel.as_deref(), device, &request.device)?;
        no_artifact_dir(request.artifact_dir.as_deref())?;
        let Some(member) = Name::new(&request.verb) else {
            let verb = &request.verb;
            return Err(rejected(human_text!(
                "{verb} is not a name",
                "이름이 아님: {verb}"
            )));
        };
        let role = &self.roles[device.role];
        let device_type = &role.device_type;
        // A verb's arguments and a reading's query arguments are read by one rule (`hbs_sim.md`
        // 5.5 item 1, contract 24): each is a parameter of the member, read against its type.
        // A stage-1 reading has no parameter, so an argument to it is refused as before.
        let (kind, kind_korean, params) = if let Some(verb) = device_type.verb(&member) {
            ("verb", "동작", &verb.params)
        } else if let Some(reading) = device_type.reading(&member) {
            ("reading", "읽기", &reading.params)
        } else {
            return Err(Refusal::Unsupported);
        };
        let args = arguments(
            (kind, kind_korean),
            &member,
            params,
            &request.args,
            &self.units,
        )?;
        if device_type.resources.aggregate(&member).is_some() {
            return self.aggregate(&role.name, &member, &args);
        }
        let role = role.name.clone();
        let now = self.world.now();
        self.fault.add(self.world.fault_ahead(&role, &member));
        let reply = self.world.invoke(&role, &member, &args);
        if matches!(self.fault, HostFault::Exit(_)) {
            let _ = self.world.take_events(self.world.pending_events());
            return encode(&Empty {});
        }
        self.take_events()?;
        match reply {
            Ok(TwinReply::Done { values }) => {
                // A verb carried out has changed the world, so its answer cannot be an error
                // any more (H51). A reading changes nothing (`hbs_sim.md` 5.4): a value it
                // cannot write is refused.
                let changed = kind == "verb";
                let values = out_values(values, now).map_err(|detail| {
                    if changed {
                        Refusal::Broken(detail)
                    } else {
                        Refusal::Rejected(detail)
                    }
                })?;
                let body = Invoked {
                    outcome: Known::Known(Outcome::Done),
                    values,
                    basis: None,
                    artifacts: None,
                };
                if changed {
                    encode_after_change(&body)
                } else {
                    encode(&body)
                }
            }
            // The twin refused as the device: the call was taken and not carried out (21.2,
            // H40). The world did not change.
            Ok(TwinReply::OutsideRating { .. } | TwinReply::Refused { .. }) => encode(&Invoked {
                outcome: Known::Known(Outcome::Rejected),
                values: Vec::new(),
                basis: None,
                artifacts: None,
            }),
            Ok(TwinReply::Unsupported) => Err(Refusal::Unsupported),
            Ok(TwinReply::Rejected { detail }) => Err(twin_refuses(&detail)),
            // An answer a later contract adds (`TwinReply` is `#[non_exhaustive]`).
            Ok(_) => Err(rejected(human_text!(
                "the twin gave an answer this version of the simulator host cannot carry",
                "이 버전의 시뮬레이터 호스트가 실을 수 없는 쌍둥이의 답"
            ))),
            Err(error) => Err(no_answer(&error)),
        }
    }

    /// The `device.invoke` of an aggregate reading: the summary and the basis it stands on. A
    /// summary the world could not compute (an arithmetic error) is `failed` and has no value.
    /// The fault plan does not count it (`hbs_sim.md`, "P3-C1").
    fn aggregate(
        &self,
        role: &Name,
        reading: &Name,
        args: &[(Name, Value)],
    ) -> Result<Box<RawValue>, Refusal> {
        let now = self.world.now();
        match self.world.aggregate(role, reading, args) {
            Ok(TwinAggregateReply::Done { basis, values }) => encode(&Invoked {
                outcome: Known::Known(Outcome::Done),
                values: out_values(values, now).map_err(Refusal::Rejected)?,
                basis: Some(Basis {
                    samples: basis.samples,
                    lost: basis.lost,
                    from_ns: basis.from.0,
                    to_ns: basis.to.0,
                    clock: Known::Known(ClockName::Virtual),
                }),
                artifacts: None,
            }),
            Ok(TwinAggregateReply::Unsupported) => Err(Refusal::Unsupported),
            Ok(TwinAggregateReply::Rejected { detail }) => Err(twin_refuses(&detail)),
            Err(SessionError::Sim(SimError::Value(_))) => encode(&Invoked {
                outcome: Known::Known(Outcome::Failed),
                values: Vec::new(),
                basis: None,
                artifacts: None,
            }),
            Err(SessionError::Sim(error)) => Err(no_answer(&error)),
        }
    }

    /// `device.safe`: every entry of the stored plan, in order, as a call of its verb without
    /// arguments, each followed by taking the world's events (21.2), or as the stop of its
    /// session. `commanded` is true when that call was carried out (`Ok(Done)`). The answer has
    /// one element per verb entry in `channels`, also of one channel, and one per session entry
    /// in `sessions`, both in the plan's order. The plan stays stored. `deadline_ms` is not
    /// looked at.
    ///
    /// Each entry answers for itself (S2-C decisions 48 item 3): an entry the world did not
    /// carry out, the world's `EventOverflow` among them, is not commanded and its reason is a
    /// channel reason (30.4); the world is as it was before that entry, and the entries before
    /// it stay done. So `device.safe` is never refused for what the world answers, and safing
    /// that was done is not undone.
    fn safe(&mut self, request: Safe) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        let Some(plan) = &device.plan else {
            let id = &request.device;
            return Err(rejected(human_text!(
                "device {id} has no stored safe plan",
                "저장된 안전 계획이 없는 장치: {id}"
            )));
        };
        let role = self.roles[device.role].name.clone();
        let channel = device.channel.clone();
        let entries = plan.entries.clone();
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by_key(|index| (entries[*index].delay_ms, *index));
        let mut channels = Vec::with_capacity(entries.len());
        let mut sessions = Vec::new();
        for index in order {
            let target = match &entries[index].target {
                Target::Verb(target) => target,
                Target::Session(id) => {
                    let stop = self.safe_stop(&request.device, id);
                    sessions.push((
                        index,
                        SafeSession {
                            session_id: id.clone(),
                            commanded: stop.commanded,
                            state: Known::Known(stop.state),
                            reason: stop.reason.map(safe_reason),
                        },
                    ));
                    continue;
                }
            };
            self.fault.add(self.world.fault_ahead(&role, target));
            let reply = self.world.invoke(&role, target, &[]);
            if matches!(self.fault, HostFault::Exit(_)) {
                let _ = self.world.take_events(self.world.pending_events());
                return encode(&Empty {});
            }
            self.take_events()?;
            let reason = crate::safety::reason(&reply);
            channels.push((
                index,
                SafeChannel {
                    commanded: reason.is_none(),
                    reason: reason.map(safe_reason),
                    endpoint: ENDPOINT.to_owned(),
                    channel: channel.clone(),
                },
            ));
        }
        channels.sort_by_key(|(index, _)| *index);
        sessions.sort_by_key(|(index, _)| *index);
        let sessions: Vec<SafeSession> = sessions.into_iter().map(|(_, session)| session).collect();
        encode_after_change(&SafeDone {
            channels: channels.into_iter().map(|(_, channel)| channel).collect(),
            sessions: (!sessions.is_empty()).then_some(sessions),
        })
    }

    /// `device.close`: stops the device's sessions, forgets the device id, its plan and its
    /// sessions, and ends its subscriptions (B3). The id is not given again, and the twin stays in
    /// the world with its rules running.
    fn close(&mut self, request: Close) -> Result<Box<RawValue>, Refusal> {
        open_device(&self.devices, &request.device)?;
        let body = encode(&Empty {})?;
        self.end_sessions(&request.device)?;
        self.devices.remove(&request.device);
        self.streams.end_device(&request.device);
        Ok(body)
    }

    /// `sim.advance` (V3): the world to `to_ns`, which is not before the current time
    /// (`out_of_range` otherwise), in steps, change instant by change instant, taking the
    /// world's events at each, whether or not a subscription is live (21.2, S2-C decisions 48
    /// item 1). It stops at the first change instant that gave a live subscription an item or
    /// at which a session ended by itself (V8); without one the answer is `to_ns`.
    ///
    /// A refusal (the step bound, an error of the world, an answer that cannot be written)
    /// leaves the world, the time and the subscriptions as they were before the `sim.advance`:
    /// the world is put back and the items are forgotten, none of which was sent (H29, section
    /// 22).
    fn advance(&mut self, request: SimAdvance) -> Result<Box<RawValue>, Refusal> {
        let now = self.world.now();
        if request.to_ns < now.0 {
            return Err(Refusal::OutOfRange);
        }
        let before = self.world.clone();
        let answer = self.steps(Nanos(request.to_ns)).and_then(|reached| {
            encode(&SimAdvanced {
                delivered_through_ns: reached.0,
            })
        });
        if answer.is_err() {
            self.world = before;
            self.streams.discard_pending();
        }
        answer
    }

    /// The steps of a `sim.advance` (21.2 step 2 and 3): to the next change instant up to `to`,
    /// its events taken, until a live subscription got an item, a session ended by itself (V8), or
    /// no change instant is left.
    fn steps(&mut self, to: Nanos) -> Result<Nanos, Refusal> {
        let mut passed = 0;
        while let Some(at) = self.world.next_event_time(to) {
            if passed == MAX_ADVANCE_STEPS {
                let (to, at) = (to.0, at.0);
                return Err(rejected(human_text!(
                    "more than {MAX_ADVANCE_STEPS} change instants come before {to} ns; the first \
                     beyond the bound is at {at} ns, and an advance to a time before it is taken",
                    "끝 시각 {to} ns 전에 바뀜 시각이 {MAX_ADVANCE_STEPS}개를 넘게 온다. 상한을 \
                     넘는 첫 바뀜 시각은 {at} ns에 있고, 그보다 앞선 시각까지의 진행은 받는다"
                )));
            }
            passed += 1;
            self.world
                .advance(at)
                .map_err(|error| advance_refused(at, &error))?;
            // The events of a reading nobody subscribed are dropped here (B5).
            self.take_events()?;
            if self.streams.has_pending() || self.a_session_finished() {
                return Ok(at);
            }
        }
        // No change instant is left up to `to`, so no event comes either.
        self.world
            .advance(to)
            .map_err(|error| advance_refused(to, &error))?;
        self.take_events()?;
        Ok(to)
    }

    /// `device.subscribe` (21.2). The checks in the order of section 22: the device, the
    /// endpoint and the channel (`rejected`), the stream (`unsupported`), a live subscription
    /// of the same stream (`rejected`, B4). `credit` 0 is taken (H24). Nothing of the world
    /// changes; nothing produced before reaches the new subscription (B5).
    fn subscribe(&mut self, request: Subscribe) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        if request.endpoint != ENDPOINT {
            return Err(wrong_endpoint(&request.endpoint));
        }
        check_channel(request.channel.as_deref(), device, &request.device)?;
        let role = &self.roles[device.role];
        let Some(stream) = Name::new(&request.stream) else {
            return Err(Refusal::Unsupported);
        };
        let got = receives(&role.device_type, &stream)?;
        if let Some(existing) = self.streams.live_on(&request.device, &stream) {
            let (stream, device) = (stream.as_str(), &request.device);
            return Err(rejected(human_text!(
                "stream {stream} of {device} already has subscription {existing}",
                "장치 {device}의 스트림 {stream}에 이미 있는 구독: {existing}"
            )));
        }
        let Some(id) = self.streams.next_id() else {
            return Err(rejected(human_text!(
                "no subscription number is left",
                "남은 구독 번호 없음"
            )));
        };
        let body = encode(&Subscribed {
            subscription: id.clone(),
        })?;
        let role = role.name.clone();
        self.streams.open(
            id,
            NewSubscription {
                device: request.device,
                role,
                stream,
                receives: got,
                credit: request.credit,
            },
        );
        Ok(body)
    }

    /// `device.mark` (21.2): the barrier of a live subscription. Nothing is pending between
    /// requests (V2, V4), so it answers at once with the `seq` of the last message sent for it
    /// (0 when none was) and [now, now] on clock `virtual` (B11, B14).
    fn mark(&mut self, request: Mark) -> Result<Box<RawValue>, Refusal> {
        let Some(mark_seq) = self.streams.last_seq(&request.subscription) else {
            let id = &request.subscription;
            return Err(rejected(human_text!(
                "subscription {id} is not live",
                "살아 있지 않은 구독: {id}"
            )));
        };
        let now = self.world.now();
        encode(&Marked {
            mark_seq,
            t: TimeInterval {
                earliest: Some(now),
                latest: now,
            },
            clock: Known::Known(ClockName::Virtual),
        })
    }

    /// Takes every event the world holds and gives each to the live subscriptions that receive
    /// it (B5, H30). An item that has no wire form breaks the session (H32).
    fn take_events(&mut self) -> Result<(), Refusal> {
        let events = self.world.take_events(self.world.pending_events());
        self.streams.route(events).map_err(Refusal::Broken)
    }
}

/// The `channel` of a call or a subscription: the one channel the device's open answer named
/// (`1`, or `twin` for a type without channels); a missing or another channel is refused (21.2,
/// H23).
fn check_channel(channel: Option<&str>, device: &OpenDevice, id: &str) -> Result<(), Refusal> {
    let own = &device.channel;
    match channel {
        Some(channel) if channel == own => Ok(()),
        Some(channel) => Err(rejected(human_text!(
            "channel {channel} is not {own}, the channel of device {id}",
            "받지 않는 채널 {channel}: 장치 {id}의 채널은 {own}"
        ))),
        None => Err(rejected(human_text!(
            "no channel is given; it is {own}",
            "채널 없음(장치의 채널은 {own})"
        ))),
    }
}

/// A twin makes no artifact: a call with a folder for one is refused.
fn no_artifact_dir(dir: Option<&str>) -> Result<(), Refusal> {
    match dir {
        None => Ok(()),
        Some(_) => Err(rejected(human_text!(
            "a folder for artifacts is given; a twin makes none",
            "아티팩트 자리가 있음(쌍둥이는 아티팩트를 만들지 않음)"
        ))),
    }
}

/// The arguments of a call of `member`, each read against the type its parameter declares. Where
/// a secret stands, the twin looks only at whether it is given (`hbs_sim.md`, "P3-C1"): a secret
/// parameter takes a marker and nothing else, a marker stands in no other parameter, and the world
/// gets an empty text for it. A value in a secret's place is refused without its letters.
fn arguments(
    (kind, kind_korean): (&str, &str),
    member: &Name,
    params: &[Param],
    given: &[(String, ArgSlot)],
    units: &UnitTable,
) -> Result<Vec<(Name, Value)>, Refusal> {
    let mut args = Vec::with_capacity(given.len());
    for (name, slot) in given {
        let Some(param) = params.iter().find(|param| param.name.as_str() == name) else {
            let member = member.as_str();
            return Err(rejected(human_text!(
                "{name} is not a parameter of {kind} {member}",
                "{kind_korean} {member}에 선언되지 않은 인자: {name}"
            )));
        };
        let secret = param.value_type == ValueType::Secret;
        let value = match slot {
            ArgSlot::Marker(_) if secret => Value::Text(String::new()),
            ArgSlot::Marker(_) => {
                return Err(rejected(human_text!(
                    "argument {name}: a secret's marker, and the parameter is no secret",
                    "인자 {name}: 비밀이 아닌 인자에 온 비밀의 표지"
                )));
            }
            ArgSlot::Value(_) if secret => {
                return Err(rejected(human_text!(
                    "argument {name}: a value, and a simulated secret is given by its marker",
                    "인자 {name}: 표지 대신 온 비밀의 값(시뮬레이션의 비밀은 표지로 줌)"
                )));
            }
            ArgSlot::Value(raw) => {
                arg_from_wire(raw, &param.value_type, units).map_err(|fault| {
                    rejected(human_text!(
                        |lang| "argument {}: {}",
                        "인자 {}: {}",
                        name,
                        text::value_fault(&fault).text(lang)
                    ))
                })?
            }
        };
        args.push((param.name.clone(), value));
    }
    Ok(args)
}

/// The refusal of a call the twin does not take.
fn twin_refuses(detail: &LocalizedText) -> Refusal {
    rejected(human_text!(
        |lang| "the twin refuses the call: {}",
        "쌍둥이가 호출을 거부함: {}",
        detail.text(lang)
    ))
}

/// The refusal of a call the world answers with an error.
fn no_answer(error: &SimError) -> Refusal {
    rejected(human_text!(
        |lang| "the world has no answer: {}",
        "세계에 답이 없음: {}",
        text::sim_error(error).text(lang)
    ))
}

/// The reason of a safe plan's entry that was not carried out, as the answer carries it.
fn safe_reason((kind, detail): (SafeReasonKind, LocalizedText)) -> SafeReason {
    SafeReason {
        kind: Known::Known(kind),
        detail: Some(text::on_wire(detail)),
    }
}

/// The refusal of an endpoint that is not the one endpoint of every opened device.
fn wrong_endpoint(endpoint: &str) -> Refusal {
    rejected(human_text!(
        "endpoint {endpoint} is not {ENDPOINT}",
        "받지 않는 끝점 {endpoint}: 기대한 끝점은 {ENDPOINT}"
    ))
}

/// What a subscription of `stream` on a device of `device_type` receives: an event reading
/// receives its own events; a stream the twin produces (`twin.streams`) receives the events of
/// the reading it `records`, or none when it records none (H35, H41). Every other name is
/// `unsupported`: a level reading, a stream the twin does not produce, a name the type does not
/// have; a derived event reading is `unsupported` with its reason, since no twin produces it
/// (`hbs_sim.md` 5.5 item 5, S2-C decisions 48 item 4, H50).
fn receives(device_type: &DeviceType, stream: &Name) -> Result<Option<(Name, Origin)>, Refusal> {
    if let Some(reading) = device_type.reading(stream) {
        if reading.class != ReadingClass::Event {
            return Err(Refusal::Unsupported);
        }
        if let Some(derived) = &reading.derived {
            let (stream, type_id, from) = (stream.as_str(), &device_type.id, derived.from.as_str());
            return Err(Refusal::UnsupportedBecause(human_text!(
                "{stream} is a derived event reading of {type_id}, computed from {from} by the \
                 engine; no twin produces it, so it cannot be simulated in this stage",
                "{type_id}의 파생 사건 읽기 {stream}: 엔진이 {from}에서 계산하고 쌍둥이는 내지 \
                 않아 이 단계에서 시뮬레이션할 수 없다"
            )));
        }
        return Ok(Some((reading.name.clone(), reading.origin)));
    }
    let Some(declared) = device_type.stream(stream) else {
        return Err(Refusal::Unsupported);
    };
    let produced = device_type
        .twin
        .as_ref()
        .is_some_and(|twin| twin.streams.contains(stream));
    if !produced {
        return Err(Refusal::Unsupported);
    }
    Ok(declared.records.as_ref().and_then(|records| {
        device_type
            .reading(records)
            .map(|reading| (reading.name.clone(), reading.origin))
    }))
}

/// The refusal of a `sim.advance` the world did not take.
fn advance_refused(to: Nanos, error: &SimError) -> Refusal {
    rejected(human_text!(
        |lang| "the world cannot advance to {} ns: {}",
        "세계가 {} ns까지 나아갈 수 없음: {}",
        to.0,
        text::sim_error(error).text(lang)
    ))
}

/// The open device with this id.
fn open_device<'a>(
    devices: &'a BTreeMap<String, OpenDevice>,
    id: &str,
) -> Result<&'a OpenDevice, Refusal> {
    devices.get(id).ok_or_else(|| not_open(id))
}

fn not_open(id: &str) -> Refusal {
    rejected(human_text!(
        "device {id} is not open",
        "열리지 않은 장치: {id}"
    ))
}

/// Reads `params` as the body of the method. A request without `params`, a body that does not
/// decode, that holds a member this version does not know, or that holds a spelling it does not
/// know is refused.
fn read<T: Body>(params: Option<&RawValue>) -> Result<T, Refusal> {
    read_body(params).map_err(Refusal::Rejected)
}

/// [`read`], with the text of what was not taken.
fn read_body<T: Body>(params: Option<&RawValue>) -> Result<T, LocalizedText> {
    let Some(params) = params else {
        return Err(human_text!(
            "the message has no params",
            "메시지에 `params` 없음"
        ));
    };
    let received = T::decode(params).map_err(|error| {
        human_text!(
            |lang| "the params cannot be read: {}",
            "`params` 읽지 못함: {}",
            text::wire_error(&error).text(lang)
        )
    })?;
    if !received.unknown_fields.is_empty() {
        let unknown = received.unknown_fields.join(", ");
        return Err(human_text!(
            "the params hold members this version does not know: {unknown}",
            "`params` 안의 이 버전이 모르는 멤버: {unknown}"
        ));
    }
    Ok(received.value)
}

/// The body as JSON. A body that cannot be written is refused: the request still gets an
/// answer. Only for a request that has not changed the world (section 22: an error answer
/// changes nothing).
fn encode<T: Body>(body: &T) -> Result<Box<RawValue>, Refusal> {
    body.encode().map_err(|error| {
        rejected(human_text!(
            |lang| "the answer cannot be written: {}",
            "답을 쓸 수 없음: {}",
            text::wire_error(&error).text(lang)
        ))
    })
}

/// The body as JSON, for a request that has changed the world and keeps the change (a verb
/// carried out, the entries of `device.safe`). A body that cannot be written ends the session
/// (H51): an error answer would say that nothing changed, and the change is not undone.
fn encode_after_change<T: Body>(body: &T) -> Result<Box<RawValue>, Refusal> {
    body.encode().map_err(|error| {
        Refusal::Broken(human_text!(
            |lang| "the answer cannot be written after the world changed: {}",
            "세계가 바뀐 뒤 답을 쓸 수 없음: {}",
            text::wire_error(&error).text(lang)
        ))
    })
}

/// The values of a `Done` answer in their wire form (`hbs_wire.md` 4 "답할 값"): each at
/// [now, now] on clock `virtual`, in the order the world gave them. `Err` says which value has
/// no wire form.
fn out_values(
    values: Vec<TwinValue>,
    now: Nanos,
) -> Result<Vec<(String, ValueOut)>, LocalizedText> {
    let at = TimeInterval {
        earliest: Some(now),
        latest: now,
    };
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        let wire = value_out_to_wire(&value.value, value.origin, at, ClockName::Virtual).map_err(
            |error| {
                human_text!(
                    |lang| "the value of field {} cannot be written: {}",
                    "필드 {}의 값을 쓸 수 없음: {}",
                    value.name.as_str(),
                    text::wire_error(&error).text(lang)
                )
            },
        )?;
        out.push((value.name.as_str().to_owned(), wire));
    }
    Ok(out)
}

/// The error answer for a refusal: the code and the message of its kind, and a `detail`
/// only for `rejected` (`hbs_sim.md` section 22). The detail is bounded
/// ([`text::bounded_detail`]): it may repeat a request text as long as a line, and the answer
/// must still fit the line limit so that the request gets it (section 25, guarantee 2). The
/// detail is the English half of the refusal's words ([`text::on_wire`]). No message comes
/// before an error answer.
fn error_reply(refusal: Refusal) -> Result<Reply, Broken> {
    let (kind, detail) = match refusal {
        Refusal::Unsupported => (ErrorKind::Unsupported, None),
        Refusal::UnsupportedBecause(detail) => (
            ErrorKind::Unsupported,
            Some(text::bounded_detail(text::on_wire(detail))),
        ),
        Refusal::OutOfRange => (ErrorKind::OutOfRange, None),
        Refusal::Rejected(detail) => (
            ErrorKind::Rejected,
            Some(text::bounded_detail(text::on_wire(detail))),
        ),
        Refusal::Broken(detail) => return Err(Broken(detail)),
    };
    let body = ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail,
        },
    }
    .encode()
    .map_err(|error| {
        Broken(human_text!(
            |lang| "the error object cannot be written: {}",
            "오류 객체를 쓸 수 없음: {}",
            text::wire_error(&error).text(lang)
        ))
    })?;
    Ok(Reply {
        messages: Vec::new(),
        fault: HostFault::None,
        answer: Answer::Error(body),
        ends_session: false,
    })
}

fn rejected(detail: LocalizedText) -> Refusal {
    Refusal::Rejected(detail)
}

/// Whether an opaque member is the empty JSON object (white space between the braces taken).
fn is_empty_object(raw: &RawJson) -> bool {
    RawValue::from_string(raw.get().to_owned())
        .ok()
        .and_then(|raw| {
            hbs_rpc::object_fields(&raw)
                .ok()
                .map(|fields| fields.is_empty())
        })
        .unwrap_or(false)
}

/// The spelling of a value from a closed table, or the text this version does not know.
fn spelling<T>(known: &Known<T>, as_str: impl Fn(&T) -> &'static str) -> String {
    match known {
        Known::Known(value) => as_str(value).to_owned(),
        Known::Unrecognized(text) => text.clone(),
    }
}

#[cfg(test)]
mod tests {
    use hbs_rpc::RawValue;
    use hbs_schema::language::LocalizedText;
    use hbs_wire::device::{Body, Credit, ErrorObject};

    use super::{Answer, Refusal, error_reply, not_open, read_body, wrong_endpoint};
    use crate::text::check::no_english_prose;

    fn words(refusal: Refusal) -> LocalizedText {
        match refusal {
            Refusal::Rejected(text) | Refusal::UnsupportedBecause(text) | Refusal::Broken(text) => {
                text
            }
            Refusal::Unsupported | Refusal::OutOfRange => panic!("a refusal without words"),
        }
    }

    /// The refusals of a request in both languages, from the real reads and checks: params that
    /// are absent or not an object, a device that is not open, another endpoint. The Korean has
    /// no English prose outside its spellings; the English is the `detail` the wire carried
    /// before, and the error answer carries exactly the English half. The slips: a Korean
    /// template left as the English sentence, the Korean half sent on the wire, an English text
    /// changed on its way to the pair.
    #[test]
    fn a_refusal_says_why_in_both_languages_and_the_wire_carries_the_english() {
        let not_object = RawValue::from_string("[]".to_owned()).unwrap();
        let cases = [
            (
                read_body::<Credit>(None).err().unwrap(),
                "the message has no params",
            ),
            (
                read_body::<Credit>(Some(&not_object)).err().unwrap(),
                "the params cannot be read: not one JSON object",
            ),
            (words(not_open("d9")), "device d9 is not open"),
            (words(wrong_endpoint("raw")), "endpoint raw is not twin"),
        ];
        for (text, english) in cases {
            assert_eq!(text.english, english);
            no_english_prose(&text.korean);
            let Ok(reply) = error_reply(Refusal::Rejected(text)) else {
                panic!("no error answer");
            };
            let Answer::Error(body) = reply.answer else {
                panic!("a result for a refusal");
            };
            let error = ErrorObject::decode(&body).unwrap().value;
            assert_eq!(error.data.detail.as_deref(), Some(english));
        }
    }
}
