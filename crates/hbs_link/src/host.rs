use std::{
    collections::VecDeque,
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use futures::{channel::oneshot, future::poll_fn};
use hbs_engine::{
    CallParts, CheckedCall, ConnectionFailure, ExchangeOutcome, Input, SafetyEffect, SafetyInput,
    UnknownCause,
};
use hbs_rpc::{Error, ErrorKind, Exit, RawValue, TerminationSignal, wait_until};
use hbs_schema::{Detail, Name, Nanos, TimeSpan};
use hbs_wire::device::{self, Body, Method};

use crate::{
    AdapterAdmission, ControlRequest, ENDPOINTS_MAX, EndpointLaunch, EndpointRole, LinkError,
    LinkErrorKind, LinkEvent, Ticket,
};
use crate::{
    intake::Subscriptions,
    reply::{self, Opened},
    session::{Answer, Exchange, Link, Next},
    why::Why,
};

const REPLY_LIMIT: Duration = Duration::from_secs(10);
const PENDING_MAX: usize = hbs_rpc::MAX_PENDING_REQUESTS + 1;
const HOST_QUEUE_MAX: usize = ENDPOINTS_MAX * PENDING_MAX;

fn elapsed(epoch: Instant) -> Result<Nanos, LinkError> {
    u64::try_from(epoch.elapsed().as_nanos())
        .map(Nanos)
        .map_err(|_| failure(LinkErrorKind::Deadline, "host clock overflow"))
}

pub(crate) fn failure(kind: LinkErrorKind, detail: impl Into<String>) -> LinkError {
    LinkError::new(kind, detail)
}

pub(crate) fn admit(role: &EndpointRole) -> Result<(), LinkError> {
    match role {
        EndpointRole::Driver {
            admission: AdapterAdmission::ProductUnverified,
            ..
        } => Err(failure(
            LinkErrorKind::ProductUnverified,
            "product pack is not verified",
        )),
        EndpointRole::Driver {
            admission: AdapterAdmission::NotAllowed(detail),
            ..
        } => Err(failure(
            LinkErrorKind::NotAllowed,
            match &detail.text {
                Some(text) => format!("{}: {text}", detail.kind),
                None => detail.kind.clone(),
            },
        )),
        _ => Ok(()),
    }
}

fn rpc_error(error: &Error) -> LinkError {
    let kind = match error.kind {
        ErrorKind::QueueFull | ErrorKind::PendingLimit => LinkErrorKind::QueueFull,
        ErrorKind::Closed => LinkErrorKind::Closed,
        _ => LinkErrorKind::Transport,
    };
    failure(kind, error.to_string())
}

enum Purpose {
    Control,
    Open {
        safe_only: bool,
    },
    Invoke(CallParts),
    Plan {
        device: Name,
        revision: u64,
    },
    Safe {
        device: Name,
        channels: Vec<(String, String)>,
        started: Nanos,
    },
    Health {
        device: Name,
        started: Nanos,
    },
}

struct Pending {
    ticket: Ticket,
    exchange: Exchange,
    purpose: Purpose,
    limit: Duration,
}

/// Explicit routing facts supplied after the host validates an open reply. No name is
/// interpreted as an address or as a device identity.
#[derive(Clone, Debug)]
pub struct DeviceBinding {
    pub name: Name,
    pub handle: String,
    pub channels: Vec<(String, String)>,
}

struct Endpoint {
    name: Name,
    role: EndpointRole,
    link: Option<Link>,
    pending: Vec<Pending>,
    devices: Vec<DeviceBinding>,
    ending: Option<oneshot::Receiver<Result<Exit, Error>>>,
    closed: Option<TerminationSignal>,
    loss_reported: bool,
    restart_attempted: bool,
    ended: bool,
    launch: Option<EndpointLaunch>,
    opens: Vec<device::DeviceOpen>,
    initialize: Option<device::Initialize>,
    restart_plan: Option<crate::RestartPlan>,
    /// The restart in flight and the bound of its own waits ([`crate::restart::bound`]).
    restarting: Option<(oneshot::Receiver<crate::restart::Attempt>, Duration)>,
    restart_refused: Option<Detail>,
    tunnel_only: bool,
    safe_only: bool,
    safe_handles: Vec<String>,
}

impl Endpoint {
    fn standalone_recovery_role(&self, role: &Name) -> bool {
        !self.safe_only
            && self.link.as_ref().is_some_and(|link| {
                link.opened().iter().any(|(bound, opened)| {
                    bound == role && self.safe_handles.contains(&opened.device)
                })
            })
    }
}

/// Each endpoint owns its RPC worker; no wait for a device answer blocks another endpoint.
pub struct EndpointHost {
    endpoints: Vec<Endpoint>,
    queued: VecDeque<LinkEvent>,
    next_ticket: u64,
    cursor: usize,
    epoch: Instant,
}

impl fmt::Debug for EndpointHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EndpointHost")
            .field("connection_count", &self.endpoints.len())
            .field("queued", &self.queued.len())
            .finish_non_exhaustive()
    }
}

impl Default for EndpointHost {
    fn default() -> Self {
        Self {
            endpoints: Vec::new(),
            queued: VecDeque::new(),
            next_ticket: 1,
            cursor: 0,
            epoch: Instant::now(),
        }
    }
}

impl EndpointHost {
    pub fn new() -> Self {
        Self::default()
    }

    fn admit_endpoint(&self, name: &Name, role: &EndpointRole) -> Result<(), LinkError> {
        if self.endpoints.len() >= ENDPOINTS_MAX {
            return Err(failure(
                LinkErrorKind::EndpointLimit,
                "at most 16 endpoints may be hosted",
            ));
        }
        if self.endpoints.iter().any(|endpoint| endpoint.name == *name) {
            return Err(failure(LinkErrorKind::DuplicateEndpoint, name.as_str()));
        }
        admit(role)
    }

    pub fn launch(&mut self, launch: EndpointLaunch) -> Result<(), LinkError> {
        self.admit_endpoint(&launch.name, &launch.role)?;
        let link = Link::launch_endpoint(&launch, REPLY_LIMIT)
            .map_err(|why| failure(LinkErrorKind::Launch, why.reason(REPLY_LIMIT)))?;
        self.endpoints.push(Endpoint {
            name: launch.name.clone(),
            role: launch.role.clone(),
            link: Some(link),
            pending: Vec::new(),
            devices: Vec::new(),
            ending: None,
            closed: None,
            loss_reported: false,
            restart_attempted: false,
            ended: false,
            launch: Some(launch),
            opens: Vec::new(),
            initialize: None,
            restart_plan: None,
            restarting: None,
            restart_refused: None,
            tunnel_only: false,
            safe_only: false,
            safe_handles: Vec::new(),
        });
        Ok(())
    }

    #[cfg(feature = "fixtures")]
    pub(crate) fn memory(&mut self, name: Name, role: EndpointRole) -> Result<(), LinkError> {
        self.admit_endpoint(&name, &role)?;
        self.endpoints.push(Endpoint {
            name,
            role,
            link: None,
            pending: Vec::new(),
            devices: Vec::new(),
            ending: None,
            closed: None,
            loss_reported: false,
            restart_attempted: false,
            ended: false,
            launch: None,
            opens: Vec::new(),
            initialize: None,
            restart_plan: None,
            restarting: None,
            restart_refused: None,
            tunnel_only: false,
            safe_only: false,
            safe_handles: Vec::new(),
        });
        Ok(())
    }

    fn index(&self, name: &Name) -> Result<usize, LinkError> {
        self.endpoints
            .iter()
            .position(|endpoint| endpoint.name == *name)
            .ok_or_else(|| failure(LinkErrorKind::UnknownEndpoint, name.as_str()))
    }

    fn ticket(&mut self) -> Result<Ticket, LinkError> {
        let ticket = Ticket(self.next_ticket);
        self.next_ticket = self
            .next_ticket
            .checked_add(1)
            .ok_or_else(|| failure(LinkErrorKind::Protocol, "request ticket exhausted"))?;
        Ok(ticket)
    }

    fn queue(&mut self, event: LinkEvent) -> Result<(), LinkError> {
        if self.queued.len() >= HOST_QUEUE_MAX {
            return Err(failure(
                LinkErrorKind::QueueFull,
                "host event queue is full",
            ));
        }
        self.queued.push_back(event);
        Ok(())
    }

    pub fn bind_role(
        &mut self,
        endpoint: &Name,
        role: Name,
        opened: Opened,
    ) -> Result<(), LinkError> {
        let index = self.index(endpoint)?;
        let link = self.endpoints[index]
            .link
            .as_mut()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?;
        if link.opened().iter().any(|(bound, _)| *bound == role) {
            return Err(failure(LinkErrorKind::Protocol, "role is already bound"));
        }
        link.keep(role, opened);
        Ok(())
    }

    pub fn bind_device(&mut self, endpoint: &Name, device: DeviceBinding) -> Result<(), LinkError> {
        let index = self.index(endpoint)?;
        if self.endpoints.iter().any(|endpoint| {
            endpoint
                .devices
                .iter()
                .any(|bound| bound.name == device.name)
        }) {
            return Err(failure(LinkErrorKind::Protocol, "device is already bound"));
        }
        self.endpoints[index].devices.push(device);
        Ok(())
    }

    pub fn register_restart(
        &mut self,
        endpoint: &Name,
        plan: crate::RestartPlan,
    ) -> Result<(), LinkError> {
        let index = self.index(endpoint)?;
        let bound = &mut self.endpoints[index];
        if bound.initialize.as_ref() != Some(&plan.initialize)
            || plan.devices.len() != bound.devices.len()
            || plan.devices.iter().enumerate().any(|(index, device)| {
                device.description.connection != *endpoint
                    || !bound.opens.contains(&device.open)
                    || !bound
                        .devices
                        .iter()
                        .any(|known| known.name == device.description.name)
                    || plan.devices[..index]
                        .iter()
                        .any(|earlier| earlier.description.name == device.description.name)
            })
        {
            return Err(failure(
                LinkErrorKind::Protocol,
                "restart must name the exact previously opened devices",
            ));
        }
        bound.restart_plan = Some(plan);
        Ok(())
    }

    #[cfg(feature = "fixtures")]
    pub(crate) fn tunnel_only(&mut self, endpoint: &Name) -> Result<(), LinkError> {
        let index = self.index(endpoint)?;
        self.endpoints[index].tunnel_only = true;
        Ok(())
    }

    pub fn subscriptions(&mut self, endpoint: &Name) -> Result<&mut Subscriptions, LinkError> {
        let index = self.index(endpoint)?;
        self.endpoints[index]
            .link
            .as_mut()
            .map(|link| &mut link.streams)
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))
    }

    pub fn process_stamp(&self, endpoint: &Name) -> Result<hbs_rpc::ProcessStamp, LinkError> {
        self.endpoints[self.index(endpoint)?]
            .link
            .as_ref()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?
            .worker()
            .stamp()
            .map_err(|error| rpc_error(&error))
    }

    #[cfg(feature = "fixtures")]
    pub fn termination(&self, endpoint: &Name) -> Result<TerminationSignal, LinkError> {
        let endpoint = &self.endpoints[self.index(endpoint)?];
        Ok(endpoint
            .link
            .as_ref()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?
            .worker()
            .termination())
    }

    pub fn invoke(
        &mut self,
        endpoint: &Name,
        call: CheckedCall,
        deadline_ms: u64,
    ) -> Result<Ticket, LinkError> {
        let index = self.index(endpoint)?;
        let endpoint = &self.endpoints[index];
        if endpoint.standalone_recovery_role(call.role()) {
            return Err(failure(
                LinkErrorKind::Protocol,
                "standalone recovery requires its connection-owned confirmation",
            ));
        }
        let link = endpoint
            .link
            .as_ref()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?;
        let (parts, body) = link.prepare(call, deadline_ms);
        if parts.kind.session().is_some() {
            return Err(failure(
                LinkErrorKind::Protocol,
                "no bench adapter runs a session in this stage",
            ));
        }
        if endpoint.safe_only
            && (parts.kind != hbs_engine::CallKind::Reading
                || parts.cause != hbs_engine::CallCause::SafeConfirm)
        {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe-only endpoint permits only guarded safety confirmation reads",
            ));
        }
        self.start(index, Method::DeviceInvoke, body, Purpose::Invoke(parts))
    }

    /// The guarded declaration selects the reading. Its serial belongs to this live connection.
    ///
    /// A description produced for another recovery session cannot enter the ordinary guard route.
    /// ```compile_fail,E0308
    /// fn bypass<C>(mut detached: hbs_engine::RecoverySession<C>, host: &mut hbs_link::EndpointHost,
    ///              endpoint: &hbs_schema::Name, confirm: &hbs_engine::RecoveryConfirmation<'_>) {
    ///     detached.with_confirmation(confirm, |call| host.invoke(endpoint, call, 5000));
    /// }
    /// ```
    pub fn confirm_recovery(
        &mut self,
        endpoint: &Name,
        confirmation: &hbs_engine::RecoveryConfirmation<'_>,
        deadline_ms: u64,
    ) -> Result<Ticket, LinkError> {
        let index = self.index(endpoint)?;
        let endpoint = &mut self.endpoints[index];
        if !endpoint.standalone_recovery_role(confirmation.role()) {
            return Err(failure(
                LinkErrorKind::Protocol,
                "recovery confirmation needs a role opened independently in safe-only mode",
            ));
        }
        let link = endpoint
            .link
            .as_mut()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?;
        let (parts, body) = link
            .prepare_recovery(confirmation, deadline_ms)
            .ok_or_else(|| failure(LinkErrorKind::Protocol, "recovery call serial exhausted"))?;
        self.start(index, Method::DeviceInvoke, body, Purpose::Invoke(parts))
    }

    fn refused(&mut self, index: usize, error: &Error) -> LinkError {
        let endpoint = &mut self.endpoints[index];
        // An adapter whose end was confirmed reports no loss (`poll_endpoint`): the refusal names
        // none, so no caller waits for one (ENG-LATE fix round 1).
        if endpoint.ended {
            return rpc_error(error);
        }
        if error.kind == ErrorKind::Closed {
            if let Some(link) = &endpoint.link {
                endpoint.closed = Some(link.worker().termination());
            }
        } else if !endpoint.loss_reported {
            let name = endpoint.name.clone();
            if let Err(full) = self.queue(LinkEvent::Lost {
                endpoint: name,
                failure: ConnectionFailure::Unresponsive,
                detail: Why::Transport(error.to_string()).detail(),
            }) {
                return full;
            }
            self.endpoints[index].loss_reported = true;
        }
        let mut send_error = rpc_error(error);
        send_error.loss = Some(self.endpoints[index].name.clone());
        send_error
    }

    fn start(
        &mut self,
        index: usize,
        method: Method,
        body: Result<Box<RawValue>, hbs_wire::WireError>,
        purpose: Purpose,
    ) -> Result<Ticket, LinkError> {
        self.start_with_limit(index, method, body, purpose, REPLY_LIMIT)
    }

    fn start_with_limit(
        &mut self,
        index: usize,
        method: Method,
        body: Result<Box<RawValue>, hbs_wire::WireError>,
        purpose: Purpose,
        limit: Duration,
    ) -> Result<Ticket, LinkError> {
        let body = body.map_err(|error| failure(LinkErrorKind::Protocol, format!("{error:?}")))?;
        if self.endpoints[index].pending.len() >= PENDING_MAX {
            return Err(self.refused(
                index,
                &crate::worker::error(ErrorKind::QueueFull, "endpoint pending request bound"),
            ));
        }
        let ticket = self.ticket()?;
        let link = self.endpoints[index]
            .link
            .as_ref()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?;
        match link.start(method, &body) {
            Ok(exchange) => {
                self.endpoints[index].pending.push(Pending {
                    ticket,
                    exchange,
                    purpose,
                    limit,
                });
                Ok(ticket)
            }
            Err(error) => Err(self.refused(index, &error)),
        }
    }

    pub fn control(
        &mut self,
        endpoint: &Name,
        request: ControlRequest,
    ) -> Result<Option<Ticket>, LinkError> {
        let index = self.index(endpoint)?;
        if self.endpoints[index].safe_only
            && matches!(
                request,
                ControlRequest::Initialize(_)
                    | ControlRequest::Discover(_)
                    | ControlRequest::Open(_)
                    | ControlRequest::Subscribe(_)
                    | ControlRequest::Advance(_)
            )
        {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe-only endpoint cannot resume a normal session",
            ));
        }
        if self.endpoints[index].tunnel_only && matches!(request, ControlRequest::Discover(_)) {
            return Err(failure(
                LinkErrorKind::Protocol,
                "practice tunnel cannot enumerate local devices",
            ));
        }
        // A stored session entry makes the answer to `device.safe` one this host does not
        // understand (`reply::safe_body`), and the host starts no session: such a plan is not
        // sent, and none is sent with the entry left out.
        if let ControlRequest::SafePlan(plan) = &request
            && plan.plan.iter().any(|entry| entry.session_id.is_some())
        {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe plan entry stops a session, which this host does not run",
            ));
        }
        if let ControlRequest::Open(open) = &request {
            if self.endpoints[index].tunnel_only
                && device::TunnelAddress::parse(&open.address).is_none()
            {
                return Err(failure(
                    LinkErrorKind::Protocol,
                    "practice tunnel cannot open a device address",
                ));
            }
            if self.endpoints[index].opens.len() >= hbs_rpc::MAX_PENDING_REQUESTS {
                return Err(failure(
                    LinkErrorKind::QueueFull,
                    "endpoint open request bound",
                ));
            }
        }
        let open = match &request {
            ControlRequest::Open(open) => Some(open.clone()),
            _ => None,
        };
        let initialize = match &request {
            ControlRequest::Initialize(initialize) => Some(initialize.clone()),
            _ => None,
        };
        let credit = match &request {
            ControlRequest::Credit(credit) => Some(credit.clone()),
            _ => None,
        };
        if credit
            .as_ref()
            .is_some_and(|credit| credit.credit != crate::STREAM_CREDIT)
        {
            return Err(failure(
                LinkErrorKind::Protocol,
                "credit differs from the subscription budget",
            ));
        }
        let (method, body, notification) = control_body(request);
        if !notification {
            let purpose = open
                .as_ref()
                .map_or(Purpose::Control, |open| Purpose::Open {
                    safe_only: open.mode == hbs_wire::Known::Known(device::OpenMode::SafeOnly),
                });
            let ticket = self.start(index, method, body, purpose)?;
            if let Some(open) = open {
                self.endpoints[index].opens.push(open);
            }
            if let Some(initialize) = initialize {
                self.endpoints[index].initialize = Some(initialize);
            }
            return Ok(Some(ticket));
        }
        let body = body.map_err(|error| failure(LinkErrorKind::Protocol, format!("{error:?}")))?;
        let link = self.endpoints[index]
            .link
            .as_ref()
            .ok_or_else(|| failure(LinkErrorKind::Closed, "memory peer has no process"))?;
        match link.notify(method, &body) {
            Ok(()) => {
                if let Some(credit) = credit
                    && let Some(link) = &mut self.endpoints[index].link
                {
                    link.streams.credited(&credit.subscription);
                }
                Ok(None)
            }
            Err(error) => Err(self.refused(index, &error)),
        }
    }

    fn device(&self, name: &Name) -> Result<(usize, DeviceBinding), LinkError> {
        self.endpoints
            .iter()
            .enumerate()
            .find_map(|(index, endpoint)| {
                endpoint
                    .devices
                    .iter()
                    .find(|device| device.name == *name)
                    .map(|device| (index, device.clone()))
            })
            .ok_or_else(|| {
                failure(
                    LinkErrorKind::Protocol,
                    format!("unbound device {}", name.as_str()),
                )
            })
    }

    pub fn safety(&mut self, effect: SafetyEffect) -> Result<(), LinkError> {
        self.safety_at(self.now()?, effect)
    }

    pub fn safety_at(&mut self, now: Nanos, effect: SafetyEffect) -> Result<(), LinkError> {
        match effect {
            SafetyEffect::EndAdapter { connection } => {
                let index = self.index(&connection)?;
                let endpoint = &mut self.endpoints[index];
                if endpoint.ending.is_some() {
                    return Err(failure(
                        LinkErrorKind::Protocol,
                        "termination is already pending",
                    ));
                }
                endpoint.ending = Some(
                    endpoint
                        .link
                        .as_ref()
                        .ok_or_else(|| {
                            failure(LinkErrorKind::Closed, "memory peer has no process")
                        })?
                        .worker()
                        .end()
                        .map_err(|error| rpc_error(&error))?,
                );
                Ok(())
            }
            SafetyEffect::Cancel { connection, serial } => {
                self.control(
                    &connection,
                    ControlRequest::Cancel(device::Cancel {
                        call: serial.as_text(),
                    }),
                )?;
                Ok(())
            }
            SafetyEffect::CancelSimulator { serial } => {
                let simulators: Vec<Name> = self
                    .endpoints
                    .iter()
                    .filter(|endpoint| endpoint.role == EndpointRole::Simulator)
                    .map(|endpoint| endpoint.name.clone())
                    .collect();
                let [name] = simulators.as_slice() else {
                    return Err(failure(
                        LinkErrorKind::Protocol,
                        "cancel requires exactly one simulator",
                    ));
                };
                self.control(
                    name,
                    ControlRequest::Cancel(device::Cancel {
                        call: serial.as_text(),
                    }),
                )?;
                Ok(())
            }
            SafetyEffect::Safe {
                device,
                deadline_ms,
            } => {
                let (index, bound) = self.device(&device)?;
                self.start_with_limit(
                    index,
                    Method::DeviceSafe,
                    device::Safe {
                        device: bound.handle,
                        deadline_ms,
                    }
                    .encode(),
                    Purpose::Safe {
                        device,
                        channels: bound.channels,
                        started: now,
                    },
                    Duration::from_millis(deadline_ms).max(REPLY_LIMIT),
                )?;
                Ok(())
            }
            SafetyEffect::StorePlan {
                device,
                revision,
                entries,
            } => {
                let (index, bound) = self.device(&device)?;
                let body = device::SafePlan {
                    device: bound.handle,
                    revision,
                    plan: entries
                        .into_iter()
                        .map(|entry| device::SafePlanEntry {
                            endpoint: entry.endpoint,
                            channel: entry.channel,
                            target: entry.target.as_str().to_owned(),
                            delay_ms: entry.delay_ms,
                            grace_ms: entry.grace_ms,
                            session_id: None,
                        })
                        .collect(),
                };
                self.start(
                    index,
                    Method::DeviceSafePlan,
                    body.encode(),
                    Purpose::Plan { device, revision },
                )?;
                Ok(())
            }
            SafetyEffect::Health { device } => {
                let (index, bound) = self.device(&device)?;
                self.start(
                    index,
                    Method::DeviceHealth,
                    device::Health {
                        device: bound.handle,
                    }
                    .encode(),
                    Purpose::Health {
                        device,
                        started: now,
                    },
                )?;
                Ok(())
            }
            SafetyEffect::Kick { device } => {
                let (index, bound) = self.device(&device)?;
                let endpoint = self.endpoints[index].name.clone();
                let body = device::Kick {
                    device: bound.handle,
                }
                .encode()
                .map_err(|e| failure(LinkErrorKind::Protocol, format!("{e:?}")))?;
                let rejected = match &self.endpoints[index].link {
                    Some(link) => link.notify(Method::DeviceKick, &body).err(),
                    None => Some(crate::worker::error(
                        ErrorKind::Closed,
                        "memory peer has no process",
                    )),
                };
                if let Some(error) = rejected {
                    self.queue(LinkEvent::Device {
                        endpoint,
                        input: Input::Safety(Box::new(SafetyInput::KickRejected {
                            now,
                            device,
                            detail: Why::Transport(error.to_string()).detail(),
                        })),
                    })?;
                    return Err(self.refused(index, &error));
                }
                Ok(())
            }
            SafetyEffect::RestartSafeOnly { connection } => self.restart(connection),
            effect @ (SafetyEffect::Journal { .. } | SafetyEffect::WakeAt { .. }) => {
                self.queue(LinkEvent::Host(effect))
            }
            _ => Err(failure(LinkErrorKind::Protocol, "unknown safety effect")),
        }
    }

    fn restart(&mut self, connection: Name) -> Result<(), LinkError> {
        let index = self.index(&connection)?;
        let endpoint = &mut self.endpoints[index];
        if endpoint.restart_attempted {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe-only restart was already attempted",
            ));
        }
        endpoint.restart_attempted = true;
        let unavailable = if endpoint.role == EndpointRole::Simulator {
            Some("a simulator world cannot be recreated for safety")
        } else if !endpoint.ended {
            Some("the earlier adapter termination was not confirmed")
        } else if endpoint.restart_plan.is_none() || endpoint.launch.is_none() {
            Some("safe-only reopening inputs were not registered")
        } else {
            None
        };
        if let Some(text) = unavailable {
            endpoint.restart_refused = Some(Detail {
                kind: "restart_unavailable".to_owned(),
                text: Some(text.to_owned()),
            });
            return Ok(());
        }
        let plan = endpoint
            .restart_plan
            .take()
            .ok_or_else(|| failure(LinkErrorKind::Protocol, "restart plan disappeared"))?;
        let launch = endpoint
            .launch
            .clone()
            .ok_or_else(|| failure(LinkErrorKind::Protocol, "restart launch disappeared"))?;
        let roles = endpoint
            .link
            .as_ref()
            .map(|link| link.opened().to_vec())
            .ok_or_else(|| failure(LinkErrorKind::Closed, "restart has no earlier process"))?;
        endpoint.pending.clear();
        endpoint.closed = None;
        endpoint.link = None;
        let bound = crate::restart::bound(plan.devices.len());
        let (send, receive) = oneshot::channel();
        std::thread::Builder::new()
            .name("hbs-link-safe-reopen".to_owned())
            .spawn(move || {
                let _host_gone = send.send(crate::restart::run(launch, plan, roles));
            })
            .map_err(|error| failure(LinkErrorKind::Launch, error.to_string()))?;
        endpoint.restarting = Some((receive, bound));
        Ok(())
    }

    /// The live handle may have changed in a safe-only restart; reaped endpoints need no close.
    pub fn open_handle(&self, device: &Name) -> Option<(Name, String)> {
        self.endpoints.iter().filter(|ep| !ep.ended).find_map(|ep| {
            ep.devices
                .iter()
                .find(|d| d.name == *device)
                .map(|d| (ep.name.clone(), d.handle.clone()))
        })
    }

    /// Whether the process of `endpoint` itself was seen to exit within `limit`, for a test whose
    /// next wait must not depend on when it does. Nothing is closed.
    #[cfg(any(test, feature = "fixtures"))]
    pub fn exited(&self, endpoint: &Name, limit: Duration) -> Result<bool, LinkError> {
        let index = self.index(endpoint)?;
        let link = self.endpoints[index].link.as_ref();
        Ok(link.is_some_and(|link| link.worker().exited(limit).is_some()))
    }

    /// Close all live inputs and verify process exit before the CLI releases the bench locks.
    /// Only `Reaped::Exited` verifies it: an adapter that exited while its job or its pipes were
    /// not done is `Unsettled`, and what is left of its job may still hold the device.
    ///
    /// First every live adapter gets its EOF and is reaped, as before: waiting for a restart
    /// never delays another adapter's EOF safing. Then a safe-only restart still in flight,
    /// which may yet open the device (ENG-LATE), is awaited within the bound of the attempt's
    /// own waits, and an adapter it opened is finished as the others were. One still running
    /// past that bound is `StillRunning`, so the host keeps its locks. No restarted adapter
    /// outlives the host's hold on the bench.
    pub fn finish(
        self,
        limit: Duration,
        err: &mut dyn std::io::Write,
    ) -> Vec<(Name, hbs_rpc::Reaped)> {
        let mut reaped = Vec::new();
        let mut restarting = Vec::new();
        for endpoint in self.endpoints {
            if let Some((attempt, bound)) = endpoint.restarting {
                restarting.push((endpoint.name, attempt, bound));
            } else if !endpoint.ended
                && let Some(link) = endpoint.link
            {
                reaped.push((endpoint.name, link.finish(limit, err).reaped));
            }
        }
        for (name, mut attempt, bound) in restarting {
            match wait_until(&mut attempt, bound) {
                Ok(Ok(attempt)) => {
                    // As received; a failure to write is not reported, as for every
                    // diagnostic of a connection (`session::report`).
                    let _unreported = err.write_all(&attempt.diagnostics);
                    if let Ok(restarted) = attempt.outcome {
                        reaped.push((name, restarted.link.finish(limit, err).reaped));
                    }
                }
                // The attempt's thread ended without a result: it holds no process.
                Ok(Err(_)) => {}
                Err(_) => reaped.push((name, hbs_rpc::Reaped::StillRunning)),
            }
        }
        reaped
    }

    pub fn now(&self) -> Result<Nanos, LinkError> {
        elapsed(self.epoch)
    }

    /// Sample the host clock at completion, not before the bounded wait.
    pub fn next(&mut self, limit: Duration) -> Result<Option<LinkEvent>, LinkError> {
        let epoch = self.epoch;
        self.receive(|| elapsed(epoch), limit, |_, _| Poll::Pending)
    }

    /// A virtual-clock run stays at the supplied instant while real IO is awaited.
    pub fn next_at(&mut self, now: Nanos, limit: Duration) -> Result<Option<LinkEvent>, LinkError> {
        self.receive(|| Ok(now), limit, |_, _| Poll::Pending)
    }

    /// Wait on console/control, endpoint IO and the earliest outstanding reply deadline together.
    pub fn next_controlled(
        &mut self,
        limit: Duration,
        signal: impl FnMut(Nanos, &mut Context<'_>) -> Poll<Input>,
    ) -> Result<Option<LinkEvent>, LinkError> {
        let epoch = self.epoch;
        self.receive(|| elapsed(epoch), limit, signal)
    }

    fn receive(
        &mut self,
        clock: impl Fn() -> Result<Nanos, LinkError>,
        limit: Duration,
        mut signal: impl FnMut(Nanos, &mut Context<'_>) -> Poll<Input>,
    ) -> Result<Option<LinkEvent>, LinkError> {
        self.receive_with(
            clock,
            limit,
            |now, cx| signal(now, cx).map(LinkEvent::Engine),
            std::convert::identity,
            |_| Poll::Pending,
        )
    }
    /// Wait for the session's control mailbox, an endpoint event or a device deadline.
    /// The caller supplies a common output type for its two event sources.
    pub fn next_with<T>(
        &mut self,
        limit: Duration,
        signal: impl FnMut(Nanos, &mut Context<'_>) -> Poll<T>,
        endpoint: impl Fn(LinkEvent) -> T,
    ) -> Result<Option<T>, LinkError> {
        let epoch = self.epoch;
        self.receive_with(
            || elapsed(epoch),
            limit,
            signal,
            endpoint,
            |_| Poll::Pending,
        )
    }
    /// A code pack can produce notifications continuously. Safety mailbox and
    /// equipment responses are serviced before the independent pack stream.
    pub fn next_with_pack<T>(
        &mut self,
        limit: Duration,
        signal: impl FnMut(Nanos, &mut Context<'_>) -> Poll<T>,
        endpoint: impl Fn(LinkEvent) -> T,
        pack: impl FnMut(&mut Context<'_>) -> Poll<T>,
    ) -> Result<Option<T>, LinkError> {
        let epoch = self.epoch;
        self.receive_with(|| elapsed(epoch), limit, signal, endpoint, pack)
    }
    fn receive_with<T>(
        &mut self,
        clock: impl Fn() -> Result<Nanos, LinkError>,
        limit: Duration,
        mut signal: impl FnMut(Nanos, &mut Context<'_>) -> Poll<T>,
        endpoint: impl Fn(LinkEvent) -> T,
        mut pack: impl FnMut(&mut Context<'_>) -> Poll<T>,
    ) -> Result<Option<T>, LinkError> {
        if let Some(event) = self.queued.pop_front() {
            return Ok(Some(endpoint(event)));
        }
        let wait = self
            .endpoints
            .iter()
            .flat_map(|endpoint| &endpoint.pending)
            .map(|pending| pending.exchange.remaining(pending.limit))
            .fold(limit, Duration::min);
        let mut waiting = poll_fn(|cx| match clock() {
            Ok(now) => match signal(now, cx) {
                Poll::Ready(request) => Poll::Ready(Ok(request)),
                Poll::Pending => match self.poll(now, cx) {
                    Poll::Ready(e) => Poll::Ready(Ok(endpoint(e))),
                    Poll::Pending => pack(cx).map(Ok),
                },
            },
            Err(error) => Poll::Ready(Err(error)),
        });
        match wait_until(&mut waiting, wait) {
            Ok(event) => event.map(Some),
            Err(_) => {
                // The deadline itself wakes this wait; one final bounded poll emits expiry.
                drop(waiting);
                let mut cx = Context::from_waker(std::task::Waker::noop());
                Ok(match self.poll(clock()?, &mut cx) {
                    Poll::Ready(event) => Some(endpoint(event)),
                    Poll::Pending => None,
                })
            }
        }
    }

    pub fn record_failed(&mut self, now: Nanos, detail: Detail) -> Result<(), LinkError> {
        self.queue(LinkEvent::Engine(Input::Safety(Box::new(
            SafetyInput::RecordFailed { now, detail },
        ))))
    }

    fn poll(&mut self, now: Nanos, cx: &mut Context<'_>) -> Poll<LinkEvent> {
        if let Some(event) = self.queued.pop_front() {
            return Poll::Ready(event);
        }
        let count = self.endpoints.len();
        for offset in 0..count {
            let index = (self.cursor + offset) % count;
            let endpoint = &mut self.endpoints[index];
            let mut diagnostics = Vec::new();
            let event = poll_endpoint(endpoint, now, &mut diagnostics, cx);
            if !diagnostics.is_empty() {
                if let Some(event) = event {
                    self.queued.push_back(event);
                }
                self.cursor = (index + 1) % count;
                return Poll::Ready(LinkEvent::Diagnostic {
                    endpoint: endpoint.name.clone(),
                    bytes: diagnostics,
                });
            }
            if let Some(event) = event {
                self.cursor = (index + 1) % count;
                return Poll::Ready(event);
            }
        }
        Poll::Pending
    }
}

fn poll_endpoint(
    endpoint: &mut Endpoint,
    now: Nanos,
    diagnostics: &mut Vec<u8>,
    cx: &mut Context<'_>,
) -> Option<LinkEvent> {
    let name = endpoint.name.clone();
    if let Some(detail) = endpoint.restart_refused.take() {
        return Some(LinkEvent::Device {
            endpoint: name.clone(),
            input: Input::Safety(Box::new(SafetyInput::Restarted {
                now,
                connection: name,
                outcome: ExchangeOutcome::NotSent { detail },
                devices: Vec::new(),
            })),
        });
    }
    if let Some((restarting, _)) = &mut endpoint.restarting
        && let Poll::Ready(result) = Pin::new(restarting).poll(cx)
    {
        endpoint.restarting = None;
        let result = result.map(|attempt| {
            diagnostics.extend(attempt.diagnostics);
            attempt.outcome
        });
        let (outcome, devices) = match result {
            Ok(Ok(restarted)) => {
                endpoint.link = Some(restarted.link);
                endpoint.safe_only = true;
                endpoint.ended = false;
                endpoint.devices = restarted.devices;
                endpoint.loss_reported = false;
                (ExchangeOutcome::Done, restarted.descriptions)
            }
            Ok(Err(error)) => (
                ExchangeOutcome::NotSent {
                    detail: Detail {
                        kind: "restart_failed".to_owned(),
                        text: Some(error.to_string()),
                    },
                },
                Vec::new(),
            ),
            Err(_) => (
                ExchangeOutcome::Unknown {
                    cause: UnknownCause::ReplyLost,
                    detail: Why::OwnerDropped.detail(),
                },
                Vec::new(),
            ),
        };
        return Some(LinkEvent::Device {
            endpoint: name.clone(),
            input: Input::Safety(Box::new(SafetyInput::Restarted {
                now,
                connection: name,
                outcome,
                devices,
            })),
        });
    }
    if let Some(ending) = &mut endpoint.ending
        && let Poll::Ready(result) = Pin::new(ending).poll(cx)
    {
        endpoint.ending = None;
        let outcome = match result {
            Ok(Ok(_)) => {
                endpoint.ended = true;
                endpoint.pending.clear();
                endpoint.closed = None;
                ExchangeOutcome::Done
            }
            Ok(Err(error)) => ExchangeOutcome::Unknown {
                cause: UnknownCause::ReplyLost,
                detail: Why::Transport(error.to_string()).detail(),
            },
            Err(_) => ExchangeOutcome::Unknown {
                cause: UnknownCause::ReplyLost,
                detail: Why::OwnerDropped.detail(),
            },
        };
        return Some(LinkEvent::Device {
            endpoint: name.clone(),
            input: Input::Safety(Box::new(SafetyInput::AdapterEnded {
                now,
                connection: name,
                outcome,
            })),
        });
    }
    // EndAdapter owns this exit. Its EOF must not overtake the termination result.
    if endpoint.ending.is_some() || endpoint.ended {
        return None;
    }
    if let Some(closed) = &mut endpoint.closed {
        let Poll::Ready(reason) = Pin::new(closed).poll(cx) else {
            return None;
        };
        endpoint.closed = None;
        if !endpoint.loss_reported {
            endpoint.loss_reported = true;
            return Some(LinkEvent::Lost {
                endpoint: name,
                failure: ConnectionFailure::Closed,
                detail: Why::ended(&reason).detail(),
            });
        }
    }
    let link = endpoint.link.as_mut()?;
    for index in 0..endpoint.pending.len() {
        let pending = &mut endpoint.pending[index];
        match link.poll_next(&mut pending.exchange, pending.limit, diagnostics, cx) {
            Poll::Ready(Next::Stream(message)) => {
                return Some(LinkEvent::Stream {
                    endpoint: name,
                    message,
                });
            }
            Poll::Ready(Next::Answer(answer)) => {
                let pending = endpoint.pending.remove(index);
                if let Purpose::Open { safe_only } = &pending.purpose
                    && let Answer::Reply(message) = &answer
                    && let Some(raw) = message.field("result")
                    && let Ok(opened) = device::DeviceOpened::decode(raw)
                {
                    let handle = opened.value.device;
                    endpoint.safe_handles.retain(|previous| *previous != handle);
                    if *safe_only {
                        endpoint.safe_handles.push(handle);
                    }
                }
                return Some(completed(name, pending, answer, now));
            }
            Poll::Pending => {}
        }
    }
    if let Some(message) = link.poll_event(diagnostics, cx) {
        return Some(LinkEvent::Stream {
            endpoint: name,
            message,
        });
    }
    if !endpoint.loss_reported
        && let Poll::Ready(reason) = Pin::new(&mut link.worker().termination()).poll(cx)
    {
        endpoint.loss_reported = true;
        return Some(LinkEvent::Lost {
            endpoint: name,
            failure: ConnectionFailure::Closed,
            detail: Why::ended(&reason).detail(),
        });
    }
    None
}

fn outcome(answer: &Answer) -> ExchangeOutcome {
    match answer {
        Answer::NotWritten(why) => ExchangeOutcome::NotSent {
            detail: why.detail(),
        },
        Answer::Lost(why) => ExchangeOutcome::Unknown {
            cause: UnknownCause::ReplyLost,
            detail: why.detail(),
        },
        Answer::Elapsed => ExchangeOutcome::Unknown {
            cause: UnknownCause::Deadline,
            detail: Why::Deadline.detail(),
        },
        Answer::Reply(message) => ExchangeOutcome::Unknown {
            cause: UnknownCause::NotUnderstood,
            detail: reply::not_understood(message).detail(),
        },
    }
}

fn completed(endpoint: Name, pending: Pending, answer: Answer, now: Nanos) -> LinkEvent {
    let input = match pending.purpose {
        Purpose::Control | Purpose::Open { .. } => {
            return LinkEvent::Answer {
                endpoint,
                ticket: pending.ticket,
                answer,
                call: None,
            };
        }
        Purpose::Invoke(parts) => {
            return LinkEvent::Answer {
                endpoint,
                ticket: pending.ticket,
                answer,
                call: Some(parts),
            };
        }
        Purpose::Plan { device, revision } => SafetyInput::PlanStored {
            now,
            device,
            revision,
            outcome: match &answer {
                Answer::Reply(message) => reply::stored(message, revision),
                _ => outcome(&answer),
            },
        },
        Purpose::Safe {
            device,
            channels,
            started,
        } => {
            let (outcome, channels) = match &answer {
                Answer::Reply(message) => reply::session_safe(message, &channels),
                _ => (outcome(&answer), Vec::new()),
            };
            SafetyInput::Safed {
                device,
                outcome,
                channels,
                at: TimeSpan {
                    start: started,
                    end: now,
                },
            }
        }
        Purpose::Health { device, started } => {
            let (outcome, healthy, detail) = match &answer {
                Answer::Reply(message) => reply::health(message),
                _ => (outcome(&answer), None, None),
            };
            SafetyInput::HealthResult {
                device,
                outcome,
                healthy,
                detail,
                at: TimeSpan {
                    start: started,
                    end: now,
                },
            }
        }
    };
    LinkEvent::Device {
        endpoint,
        input: Input::Safety(Box::new(input)),
    }
}

fn control_body(
    request: ControlRequest,
) -> (Method, Result<Box<RawValue>, hbs_wire::WireError>, bool) {
    match request {
        ControlRequest::Initialize(body) => (Method::Initialize, body.encode(), false),
        ControlRequest::Discover(body) => (Method::DriverDiscover, body.encode(), false),
        ControlRequest::Open(body) => (Method::DeviceOpen, body.encode(), false),
        ControlRequest::SafePlan(body) => (Method::DeviceSafePlan, body.encode(), false),
        ControlRequest::Safe(body) => (Method::DeviceSafe, body.encode(), false),
        ControlRequest::Subscribe(body) => (Method::DeviceSubscribe, body.encode(), false),
        ControlRequest::Mark(body) => (Method::DeviceMark, body.encode(), false),
        ControlRequest::Credit(body) => (Method::DeviceCredit, body.encode(), true),
        ControlRequest::Cancel(body) => (Method::DeviceCancel, body.encode(), true),
        ControlRequest::Kick(body) => (Method::DeviceKick, body.encode(), true),
        ControlRequest::Health(body) => (Method::DeviceHealth, body.encode(), false),
        ControlRequest::Advance(body) => (Method::SimAdvance, body.encode(), false),
        ControlRequest::Close(body) => (Method::DeviceClose, body.encode(), false),
        ControlRequest::Shutdown => (Method::Shutdown, device::Empty {}.encode(), false),
    }
}

#[cfg(all(test, feature = "fixtures"))]
mod tests {
    use super::*;

    #[test]
    fn a_live_queue_refusal_names_the_unresponsive_endpoint() {
        let name = Name::new("busy").unwrap();
        let mut host = EndpointHost::new();
        host.memory(name.clone(), EndpointRole::Simulator).unwrap();
        let error = host.refused(
            0,
            &crate::worker::error(ErrorKind::QueueFull, "Flow endpoint queue is full"),
        );
        assert_eq!(error.loss_endpoint(), Some(&name));
        let second = host.refused(
            0,
            &crate::worker::error(ErrorKind::QueueFull, "Flow endpoint queue is full"),
        );
        assert_eq!(second.loss_endpoint(), Some(&name));
        let Some(LinkEvent::Lost {
            endpoint,
            failure,
            detail,
        }) = host.next_at(Nanos(7), Duration::ZERO).unwrap()
        else {
            panic!("no failure");
        };
        assert_eq!(endpoint, name);
        assert_eq!(failure, ConnectionFailure::Unresponsive);
        assert_eq!(detail.kind, "transport");
        assert!(detail.text.unwrap().contains("QueueFull"));
        assert!(host.next_at(Nanos(7), Duration::ZERO).unwrap().is_none());
    }

    #[test]
    fn a_rejected_watchdog_write_preserves_the_device_and_reason() {
        let endpoint = Name::new("example").unwrap();
        let device = Name::new("supply").unwrap();
        let mut host = EndpointHost::new();
        host.memory(endpoint.clone(), EndpointRole::Simulator)
            .unwrap();
        host.bind_device(
            &endpoint,
            DeviceBinding {
                name: device.clone(),
                channels: vec![("out".into(), "1".into())],
                handle: "d1".into(),
            },
        )
        .unwrap();
        let error = host
            .safety_at(
                Nanos(123),
                SafetyEffect::Kick {
                    device: device.clone(),
                },
            )
            .unwrap_err();
        assert_eq!(error.loss_endpoint(), Some(&endpoint));
        let Some(LinkEvent::Device {
            endpoint: seen,
            input: Input::Safety(input),
        }) = host.next_at(Nanos(124), Duration::ZERO).unwrap()
        else {
            panic!("missing kick refusal")
        };
        assert_eq!(seen, endpoint);
        assert!(
            matches!(*input,SafetyInput::KickRejected{now:Nanos(123),device:found,detail} if found==device && detail.kind=="transport" && detail.text.as_deref().is_some_and(|s|s.contains("memory peer has no process")))
        );
    }

    #[test]
    fn record_failure_and_journal_work_reach_the_engine_host_without_io() {
        let mut host = EndpointHost::new();
        let detail = Detail {
            kind: "record_failed".to_owned(),
            text: Some("EXAMPLE0001".to_owned()),
        };
        host.record_failed(Nanos(17), detail.clone()).unwrap();
        assert!(
            matches!(host.next_at(Nanos(19), Duration::ZERO).unwrap(), Some(LinkEvent::Engine(Input::Safety(input)))
            if *input == SafetyInput::RecordFailed { now: Nanos(17), detail })
        );
        let channel = hbs_engine::SessionChannel {
            device: Name::new("device").unwrap(),
            endpoint: Name::new("endpoint").unwrap(),
            role: Name::new("main").unwrap(),
            channel: "1".to_owned(),
        };
        host.safety(SafetyEffect::Journal {
            serial: hbs_engine::JournalSerial(3),
            channel: channel.clone(),
            change: hbs_engine::JournalChange::Intend(hbs_engine::JournalIntent::Energize(
                hbs_engine::JournalPlan {
                    type_id: hbs_schema::TypeId::parse("supply@1").unwrap(),
                    position: None,
                    revision: 1,
                    entries: vec![],
                },
            )),
        })
        .unwrap();
        assert!(
            matches!(host.next(Duration::ZERO).unwrap(), Some(LinkEvent::Host(SafetyEffect::Journal { serial, channel: found, .. }))
            if serial == hbs_engine::JournalSerial(3) && found == channel)
        );
    }

    /// An endpoint `name` whose safe-only restart is in flight, its attempt the test's to end:
    /// the sender gives its result; holding it keeps the attempt running, dropping it ends the
    /// attempt's thread without one.
    fn restarting(
        host: &mut EndpointHost,
        name: &str,
        bound: Duration,
    ) -> oneshot::Sender<crate::restart::Attempt> {
        let name = Name::new(name).unwrap_or_else(|| panic!("endpoint name {name}"));
        host.memory(name.clone(), EndpointRole::Simulator)
            .unwrap_or_else(|e| panic!("memory endpoint: {e:?}"));
        let (send, receive) = oneshot::channel();
        let index = host
            .index(&name)
            .unwrap_or_else(|e| panic!("endpoint index: {e:?}"));
        host.endpoints[index].restarting = Some((receive, bound));
        send
    }

    fn failed_attempt() -> crate::restart::Attempt {
        crate::restart::Attempt {
            outcome: Err(failure(LinkErrorKind::Launch, "EXAMPLE launch refused")),
            diagnostics: b"EXAMPLE_REOPEN_DIAGNOSTIC
"
            .to_vec(),
        }
    }

    /// ENG-LATE fix round 1, F3: the three ends of a restart `finish` waits for, without a
    /// process. One still running past its bound is `StillRunning` (the host then keeps its
    /// locks); one that failed is said (its diagnostics) and holds nothing; one whose thread
    /// ended without a result holds nothing. The slips: a running restart left out of the list
    /// (the locks released while it may still open the device), a failed one listed, its
    /// diagnostics dropped.
    #[test]
    fn finish_lists_a_restart_still_running_past_its_bound_and_nothing_for_one_without_a_process() {
        let mut host = EndpointHost::new();
        let failed = restarting(&mut host, "failed", Duration::from_secs(60));
        let ended = restarting(&mut host, "ended", Duration::from_secs(60));
        let _running = restarting(&mut host, "running", Duration::ZERO);
        assert!(failed.send(failed_attempt()).is_ok());
        drop(ended);
        let mut said = Vec::new();
        let reaped = host.finish(Duration::ZERO, &mut said);
        assert_eq!(reaped.len(), 1);
        assert_eq!(reaped[0].0, Name::new("running").unwrap());
        assert!(matches!(reaped[0].1, hbs_rpc::Reaped::StillRunning));
        assert_eq!(
            said,
            b"EXAMPLE_REOPEN_DIAGNOSTIC
"
        );
    }

    /// ENG-LATE fix round 1, F1: `finish` gives every live adapter its EOF, and reaps it, before
    /// it waits for a restart in flight; waiting for the restart never delays another adapter's
    /// EOF safing. The restarting endpoint comes first in the host, and its attempt ends only
    /// once the live adapter (a replay peer that answers nothing) has ended: a helper thread
    /// waits on that adapter's end, then gives the attempt its result. So `finish` returns with
    /// the live adapter reaped and nothing still running only if it ended that adapter first;
    /// in the other order the attempt waits out its bound and is `StillRunning`. The slip: a
    /// `finish` that waits for the restart before it ends the other adapters.
    #[test]
    fn finish_ends_every_live_adapter_before_it_waits_for_a_restart() {
        if hbs_testkit::supervise(
            "host::tests::finish_ends_every_live_adapter_before_it_waits_for_a_restart",
            hbs_testkit::Limits {
                case: Duration::from_secs(120),
                reap: Duration::from_secs(20),
            },
        ) == hbs_testkit::Role::Supervisor
        {
            return;
        }
        let folder = std::env::current_dir().unwrap();
        let current = std::env::current_exe().unwrap();
        let built = current
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("hbs-peer.exe");
        assert!(
            built.is_file(),
            "build hbs_testkit before this process test"
        );
        let executable = folder.join("live.exe");
        std::fs::copy(built, &executable).unwrap();
        std::fs::write(
            hbs_testkit::peer::script_path(&executable),
            b"hbs-transcript 1 an adapter that answers nothing
! hold
",
        )
        .unwrap();
        let mut host = EndpointHost::new();
        let attempt = restarting(&mut host, "restarting", Duration::from_secs(20));
        let live = Name::new("live").unwrap();
        host.launch(EndpointLaunch {
            name: live.clone(),
            executable,
            args: Vec::new(),
            pack_dir: folder,
            environment: Vec::new(),
            role: EndpointRole::Simulator,
        })
        .unwrap();
        let mut ended = host.termination(&live).unwrap();
        let helper = std::thread::spawn(move || {
            let seen = wait_until(&mut ended, Duration::from_secs(60)).is_ok();
            let _gone = attempt.send(failed_attempt());
            seen
        });
        let mut said = Vec::new();
        let reaped = host.finish(Duration::from_secs(20), &mut said);
        assert!(helper.join().unwrap(), "the live adapter never ended");
        assert_eq!(reaped.len(), 1, "{reaped:?}");
        assert_eq!(reaped[0].0, live);
        assert!(
            matches!(reaped[0].1, hbs_rpc::Reaped::Exited(_)),
            "{reaped:?}"
        );
        assert!(String::from_utf8_lossy(&said).contains("EXAMPLE_REOPEN_DIAGNOSTIC"));
    }
}
