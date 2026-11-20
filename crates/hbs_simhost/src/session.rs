//! The state of one session and the answer to each request (`hbs_sim.md` sections 21 and 22).
//!
//! The state is the world (with its clock), the table of open devices (device id to role),
//! the safe plan stored for each device and the number of the next device. A request is
//! answered with a result or with an error object; an error answer changes none of these.
//!
//! The checks are made in the order of section 22: the shape of the request and the device
//! (refused), then the conditions of `unsupported` and `out_of_range`, then the arguments of
//! `device.invoke` (refused), and the world last. A method outside bundle A is `unsupported`
//! without its `params` being read. So is a method of bundle B until S2-N15 serves it
//! (section 21.3: the stage-1 answer, which the reference `sim_faults` pins).
//!
//! What this version answers a twin of contract 24 (section 21.3). The world is S2-N10's: it
//! builds and runs the twins of the stage-2 types, with their groups, ratings and events. This
//! host gives every opened device the stage-1 endpoint (no groups, no ratings, the one channel
//! `1`), answers the twin's rating refusal `OutsideRating` with the error `rejected`, and does
//! not take the world's events, so a twin that emits fills the world's event queue until every
//! call that would add an event is the world's `EventOverflow`, answered `rejected` (an entry
//! of `device.safe`: `commanded` false). The contract's answers (section 21.2: the open answer
//! from `World::opened` with `ratings_to_wire`, the endpoint id `twin` as the one channel of a
//! type without channels, `outcome` `rejected` for `OutsideRating`, the events taken after
//! every call and change instant) are S2-N15's.

use hbs_catalog::DeviceType;
use hbs_rpc::RawValue;
use hbs_schema::{ClockName, Name, Nanos, TimeInterval, UnitTable};
use hbs_sim::{TwinReply, World};
use hbs_wire::device::{
    Body, Close, DeviceOpen, DeviceOpened, Empty, Endpoint, ErrorData, ErrorKind, ErrorObject,
    Initialize, Initialized, Invoke, Invoked, Method, OpenMode, Outcome, PeerInfo, Safe,
    SafeChannel, SafeDone, SafePlan, SafePlanStored, SimAdvance, SimAdvanced, arg_from_wire,
    value_out_to_wire,
};
use hbs_wire::{Known, PROTOCOL, RawJson, WireError};
use std::collections::BTreeMap;

use crate::text;

/// `adapter.name` of the answer to `initialize` (OD-40).
const ADAPTER_NAME: &str = "hbs-sim";

/// `adapter.version`: the package version of this build (H12). The reference transcripts
/// mask it.
const ADAPTER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The driver every `device.open` of a simulation session names (OD-5).
const DRIVER: &str = "sim";

/// The one endpoint of every opened device.
const ENDPOINT: &str = "twin";

/// The one channel of that endpoint.
const CHANNEL: &str = "1";

/// One role of the DUT profile and the type its twin is built from.
pub struct SessionRole {
    pub name: Name,
    pub device_type: DeviceType,
}

/// An open device: the role it was opened for and its stored safe plan.
struct OpenDevice {
    /// Index into [`Session::roles`].
    role: usize,
    plan: Option<StoredPlan>,
}

/// A stored safe plan: its revision and, per entry in order, the verb that reaches the safe
/// state. Every entry is endpoint `twin`, channel `1`, with no delay and no grace.
struct StoredPlan {
    revision: u64,
    targets: Vec<Name>,
}

/// Why a request gets an error answer instead of its result (`hbs_sim.md` section 22).
enum Refusal {
    Unsupported,
    OutOfRange,
    /// Every other refusal. The text says what was not taken; it is not part of the contract
    /// and it is never empty.
    Rejected(String),
}

/// The answer to one request.
pub enum Answer {
    /// The `result` body.
    Result(Box<RawValue>),
    /// The `error` body.
    Error(Box<RawValue>),
}

/// The answer to one request and whether the session ends once it is written (`shutdown`).
pub struct Reply {
    pub answer: Answer,
    pub ends_session: bool,
}

/// The state of one session (`hbs_sim.md` section 21).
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
}

impl Session {
    pub fn new(
        world: World,
        roles: Vec<SessionRole>,
        units: UnitTable,
        manifest: String,
    ) -> Session {
        let opened = vec![false; roles.len()];
        Session {
            world,
            roles,
            units,
            manifest,
            devices: BTreeMap::new(),
            opened,
            next_device: 1,
        }
    }

    /// The answer to the request `method` with `params`. `Err` only when the error object
    /// itself cannot be written, which leaves no answer to send.
    pub fn answer(&mut self, method: &str, params: Option<&RawValue>) -> Result<Reply, WireError> {
        let Some(method) = Method::parse(method) else {
            return error_reply(Refusal::Unsupported);
        };
        match self.handle(method, params) {
            Ok(body) => Ok(Reply {
                answer: Answer::Result(body),
                ends_session: method == Method::Shutdown,
            }),
            Err(refusal) => error_reply(refusal),
        }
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
            // Bundle B (contract 29b). Its service is contract 29e (`hbs_sim.md` 21.2), which
            // S2-N15 implements on the bodies of `hbs_wire` (S2-N12) and the world of contract
            // 24 (S2-N10). Until then the answer is the stage-1 one of a method outside bundle
            // A, with `params` not read (section 21.3): the reference `sim_faults` and the
            // session tests pin it (plan W-2 (a)).
            Method::DeviceSubscribe
            | Method::DeviceMark
            | Method::DeviceCredit
            | Method::DeviceEvent
            | Method::Log => Err(Refusal::Unsupported),
        }
    }

    /// `initialize`: protocol 1 and the registry digest of this session. `host` is not looked
    /// at. Nothing changes.
    fn initialize(&self, request: Initialize) -> Result<Box<RawValue>, Refusal> {
        if request.protocol != PROTOCOL {
            return Err(rejected(format!(
                "protocol {} is not protocol {PROTOCOL}",
                request.protocol
            )));
        }
        if request.manifest_sha256 != self.manifest {
            return Err(rejected(format!(
                "the registry digest {} is not the digest of this session's type files, {}",
                request.manifest_sha256, self.manifest
            )));
        }
        encode(&Initialized {
            protocol: PROTOCOL,
            adapter: PeerInfo {
                name: ADAPTER_NAME.to_owned(),
                version: ADAPTER_VERSION.to_owned(),
            },
            manifest_sha256: self.manifest.clone(),
        })
    }

    /// `device.open`: a role of the profile not opened before, with the values of a stage-1
    /// simulation session. `deadline_ms` is not looked at.
    fn open(&mut self, request: DeviceOpen) -> Result<Box<RawValue>, Refusal> {
        let Some(role) = self
            .roles
            .iter()
            .position(|role| role.name.as_str() == request.instance)
        else {
            return Err(rejected(format!(
                "instance {} is not a role of the DUT profile",
                request.instance
            )));
        };
        if self.opened[role] {
            return Err(rejected(format!(
                "role {} was already opened in this session",
                request.instance
            )));
        }
        if request.driver != DRIVER {
            return Err(rejected(format!(
                "driver {} is not the simulator's driver {DRIVER}",
                request.driver
            )));
        }
        let address = format!("{DRIVER}:{}", request.instance);
        if request.address != address {
            return Err(rejected(format!(
                "address {} is not {address}",
                request.address
            )));
        }
        if !is_empty_object(&request.settings) {
            return Err(rejected("settings are not the empty object"));
        }
        if request.mode != Known::Known(OpenMode::Normal) {
            return Err(rejected(format!(
                "mode {} is not {}",
                spelling(&request.mode, OpenMode::as_str),
                OpenMode::Normal.as_str()
            )));
        }
        if request.unit.is_some() {
            return Err(rejected("a unit is given; a simulated role has none"));
        }
        if request.target.is_some() {
            return Err(rejected("a target is given; a simulated role has none"));
        }
        let Some(after) = self.next_device.checked_add(1) else {
            return Err(rejected("no device number is left"));
        };
        let device = format!("d{}", self.next_device);
        // Contract 29e (`hbs_sim.md` 21.2) takes `groups` and `ratings` from `World::opened`,
        // the ratings written by `ratings_to_wire`, and names the one channel of a type
        // without channels (`per_channel = false`) by the endpoint id `twin` (S2-C decision 34
        // item 1, H39); S2-N15 writes that answer on the bodies of S2-N10 and S2-N12. Until
        // then this is the stage-1 answer (section 21.3) for every twin, also for one that
        // declares groups or ratings or whose type has no channels, which the world of S2-N10
        // builds and runs: for such a twin the `groups`, `ratings` and `channels` below are
        // not the contract's answer.
        let opened = DeviceOpened {
            device: device.clone(),
            identity: None,
            endpoints: vec![Endpoint {
                id: ENDPOINT.to_owned(),
                type_id: self.roles[role].device_type.id.to_string(),
                groups: Vec::new(),
                channels: vec![CHANNEL.to_owned()],
                ratings: RawJson::new(empty_object()?),
            }],
            sent: Vec::new(),
        };
        let body = encode(&opened)?;
        self.next_device = after;
        self.opened[role] = true;
        self.devices.insert(device, OpenDevice { role, plan: None });
        Ok(body)
    }

    /// `device.safe_plan`: replaces the device's plan. Every entry is endpoint `twin`,
    /// channel `1`, a verb of the type, no delay and no grace. A stored plan is replaced only
    /// by a higher revision (`out_of_range` otherwise).
    fn safe_plan(&mut self, request: SafePlan) -> Result<Box<RawValue>, Refusal> {
        let Some(device) = self.devices.get_mut(&request.device) else {
            return Err(not_open(&request.device));
        };
        let device_type = &self.roles[device.role].device_type;
        let mut targets = Vec::with_capacity(request.plan.len());
        for (index, entry) in request.plan.iter().enumerate() {
            let place = index + 1;
            if entry.endpoint != ENDPOINT {
                return Err(rejected(format!(
                    "plan entry {place}: endpoint {} is not {ENDPOINT}",
                    entry.endpoint
                )));
            }
            if entry.channel != CHANNEL {
                return Err(rejected(format!(
                    "plan entry {place}: channel {} is not {CHANNEL}",
                    entry.channel
                )));
            }
            let Some(target) =
                Name::new(&entry.target).filter(|target| device_type.verb(target).is_some())
            else {
                return Err(rejected(format!(
                    "plan entry {place}: {} is not a verb of {}",
                    entry.target, device_type.id
                )));
            };
            if entry.delay_ms != 0 || entry.grace_ms != 0 {
                return Err(rejected(format!(
                    "plan entry {place}: a delay or a grace is given; a simulated plan has none"
                )));
            }
            targets.push(target);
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
            targets,
        });
        Ok(body)
    }

    /// `device.invoke` (`hbs_sim.md` 21.1). `call` and `deadline_ms` are not looked at.
    fn invoke(&mut self, request: Invoke) -> Result<Box<RawValue>, Refusal> {
        let role = open_device(&self.devices, &request.device)?.role;
        if request.endpoint != ENDPOINT {
            return Err(rejected(format!(
                "endpoint {} is not {ENDPOINT}",
                request.endpoint
            )));
        }
        match request.channel.as_deref() {
            Some(CHANNEL) => {}
            Some(channel) => {
                return Err(rejected(format!("channel {channel} is not {CHANNEL}")));
            }
            None => return Err(rejected(format!("no channel is given; it is {CHANNEL}"))),
        }
        let Some(member) = Name::new(&request.verb) else {
            return Err(rejected(format!("{} is not a name", request.verb)));
        };
        let role = &self.roles[role];
        let device_type = &role.device_type;
        let args = if let Some(verb) = device_type.verb(&member) {
            let mut args = Vec::with_capacity(request.args.len());
            for (name, raw) in &request.args {
                let Some(param) = verb.params.iter().find(|param| param.name.as_str() == name)
                else {
                    return Err(rejected(format!(
                        "{name} is not a parameter of verb {}",
                        member.as_str()
                    )));
                };
                let value =
                    arg_from_wire(raw, &param.value_type, &self.units).map_err(|fault| {
                        rejected(format!("argument {name}: {}", text::value_fault(&fault)))
                    })?;
                args.push((param.name.clone(), value));
            }
            args
        } else if device_type.reading(&member).is_some() {
            if !request.args.is_empty() {
                return Err(rejected(format!(
                    "reading {} takes no argument",
                    member.as_str()
                )));
            }
            Vec::new()
        } else {
            return Err(Refusal::Unsupported);
        };
        let now = self.world.now();
        match self.world.invoke(&role.name, &member, &args) {
            Ok(TwinReply::Done { values }) => {
                let at = TimeInterval {
                    earliest: Some(now),
                    latest: now,
                };
                let mut out = Vec::with_capacity(values.len());
                for value in values {
                    let wire =
                        value_out_to_wire(&value.value, value.origin, at, ClockName::Virtual)
                            .map_err(|error| {
                                rejected(format!(
                                    "the value of field {} cannot be written: {}",
                                    value.name.as_str(),
                                    text::wire_error(&error)
                                ))
                            })?;
                    out.push((value.name.as_str().to_owned(), wire));
                }
                encode(&Invoked {
                    outcome: Known::Known(Outcome::Done),
                    values: out,
                })
            }
            Ok(TwinReply::Unsupported) => Err(Refusal::Unsupported),
            Ok(TwinReply::Rejected { detail }) => {
                Err(rejected(format!("the twin refuses the call: {detail}")))
            }
            // `OutsideRating`, the twin's rating refusal (`hbs_sim.md` 2.2), and any answer a
            // later contract adds. Contract 29e carries `OutsideRating` as the device's refusal,
            // `outcome` `rejected` (section 21.2), which S2-N15 writes; this version carries
            // none of them and answers the error `rejected` (section 21.3).
            Ok(_) => Err(rejected(
                "the twin gave an answer this version of the simulator host cannot carry",
            )),
            Err(error) => Err(rejected(format!(
                "the world has no answer: {}",
                text::sim_error(&error)
            ))),
        }
    }

    /// `device.safe`: every entry of the stored plan, in order, as a call of its verb without
    /// arguments. `commanded` is true when that call was carried out. The plan stays stored.
    /// `deadline_ms` is not looked at.
    fn safe(&mut self, request: Safe) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        let Some(plan) = &device.plan else {
            return Err(rejected(format!(
                "device {} has no stored safe plan",
                request.device
            )));
        };
        let role = &self.roles[device.role].name;
        let mut channels = Vec::with_capacity(plan.targets.len());
        for target in &plan.targets {
            let commanded = matches!(
                self.world.invoke(role, target, &[]),
                Ok(TwinReply::Done { .. })
            );
            channels.push(SafeChannel {
                endpoint: ENDPOINT.to_owned(),
                channel: CHANNEL.to_owned(),
                commanded,
            });
        }
        encode(&SafeDone { channels })
    }

    /// `device.close`: forgets the device id and its plan. The id is not given again, and the
    /// twin stays in the world with its rules running.
    fn close(&mut self, request: Close) -> Result<Box<RawValue>, Refusal> {
        open_device(&self.devices, &request.device)?;
        let body = encode(&Empty {})?;
        self.devices.remove(&request.device);
        Ok(body)
    }

    /// `sim.advance`: the world to `to_ns`, which is not before the current time
    /// (`out_of_range` otherwise). The current time itself is taken.
    fn advance(&mut self, request: SimAdvance) -> Result<Box<RawValue>, Refusal> {
        let now = self.world.now();
        if request.to_ns < now.0 {
            return Err(Refusal::OutOfRange);
        }
        let body = encode(&SimAdvanced {
            delivered_through_ns: request.to_ns,
        })?;
        self.world.advance(Nanos(request.to_ns)).map_err(|error| {
            rejected(format!(
                "the world cannot advance to {} ns: {}",
                request.to_ns,
                text::sim_error(&error)
            ))
        })?;
        Ok(body)
    }
}

/// The open device with this id.
fn open_device<'a>(
    devices: &'a BTreeMap<String, OpenDevice>,
    id: &str,
) -> Result<&'a OpenDevice, Refusal> {
    devices.get(id).ok_or_else(|| not_open(id))
}

fn not_open(id: &str) -> Refusal {
    rejected(format!("device {id} is not open"))
}

/// Reads `params` as the body of the method. A request without `params`, a body that does not
/// decode, that holds a member this version does not know, or that holds a spelling it does not
/// know is refused.
fn read<T: Body>(params: Option<&RawValue>) -> Result<T, Refusal> {
    let Some(params) = params else {
        return Err(rejected("the request has no params"));
    };
    let received = T::decode(params).map_err(|error| {
        rejected(format!(
            "the params cannot be read: {}",
            text::wire_error(&error)
        ))
    })?;
    if !received.unknown_fields.is_empty() {
        return Err(rejected(format!(
            "the params hold members this version does not know: {}",
            received.unknown_fields.join(", ")
        )));
    }
    Ok(received.value)
}

/// The body as JSON. A body that cannot be written is refused: the request still gets an
/// answer.
fn encode<T: Body>(body: &T) -> Result<Box<RawValue>, Refusal> {
    body.encode().map_err(|error| {
        rejected(format!(
            "the answer cannot be written: {}",
            text::wire_error(&error)
        ))
    })
}

/// The error answer for a refusal: the code and the message of its kind, and a `detail`
/// only for `rejected` (`hbs_sim.md` section 22). The detail is bounded
/// ([`text::bounded_detail`]): it may repeat a request text as long as a line, and the answer
/// must still fit the line limit so that the request gets it (section 25, guarantee 2).
fn error_reply(refusal: Refusal) -> Result<Reply, WireError> {
    let (kind, detail) = match refusal {
        Refusal::Unsupported => (ErrorKind::Unsupported, None),
        Refusal::OutOfRange => (ErrorKind::OutOfRange, None),
        Refusal::Rejected(detail) => (ErrorKind::Rejected, Some(text::bounded_detail(detail))),
    };
    let body = ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail,
        },
    }
    .encode()?;
    Ok(Reply {
        answer: Answer::Error(body),
        ends_session: false,
    })
}

fn rejected(detail: impl Into<String>) -> Refusal {
    Refusal::Rejected(detail.into())
}

/// The empty JSON object.
fn empty_object() -> Result<Box<RawValue>, Refusal> {
    RawValue::from_string("{}".to_owned())
        .map_err(|error| rejected(format!("the empty object cannot be written: {error}")))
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
