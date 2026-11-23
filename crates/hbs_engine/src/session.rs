//! Private session facts and authority. No address, IO, wall clock or public arming token.

use hbs_bench::{IdentityState, identity_state};
use hbs_catalog::PackState;
use hbs_record::{ArmEvent, ArmState, Capability, EventBody, RevocationReason, VerificationLevel};
use hbs_schema::{Detail, Digest, EffectClass, Name, Nanos, Quantity};

use crate::fit::SafeFit;
use crate::run::{Context, unexpected};
use crate::safety::*;
use crate::{Effect, EngineError, ExchangeOutcome, OpenedRole};

/// Possession cannot escape this module. Debug output deliberately contains no token value.
#[derive(Clone)]
struct ArmToken;

impl std::fmt::Debug for ArmToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<private arming authority>")
    }
}

#[derive(Clone, Debug)]
pub(crate) struct DeviceState {
    pub(crate) description: SessionDevice,
    pub(crate) identity: SessionIdentity,
    pub(crate) plan: Vec<SessionPlanEntry>,
    pub(crate) revision: u64,
    pub(crate) stored: bool,
    pub(crate) storing: bool,
    pub(crate) attempted: bool,
    pub(crate) store_until: Option<Nanos>,
    pub(crate) generation: u64,
    pub(crate) kicks_enabled: bool,
    pub(crate) unavailable: Option<Detail>,
    /// A declaration-based bound; missing declarations stay an error, never a zero budget.
    pub(crate) budget_ms: Result<u64, Detail>,
}

#[derive(Clone, Debug)]
pub(crate) struct Session {
    pub(crate) description: SessionDescription,
    pub(crate) devices: Vec<DeviceState>,
    pub(crate) opened: Vec<OpenedRole>,
    token: Option<ArmToken>,
    pub(crate) arming: Option<Box<crate::arming::Arming>>,
    pub(crate) idle_at: Option<Nanos>,
    pub(crate) pause_at: Option<Nanos>,
    pub(crate) kick_at: Option<Nanos>,
}

pub(crate) fn reason(kind: &str, text: impl Into<String>) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: Some(text.into()),
    }
}

pub(crate) fn after(now: Nanos, milliseconds: u64) -> Result<Nanos, EngineError> {
    milliseconds
        .checked_mul(1_000_000)
        .and_then(|delta| now.0.checked_add(delta))
        .map(Nanos)
        .ok_or_else(|| unexpected("the session deadline overflows nanoseconds"))
}

fn bounded_duration(value: Option<&Quantity>, ceiling_ms: u64) -> Result<u64, EngineError> {
    let ceiling = ceiling_ms
        .checked_mul(1_000_000)
        .ok_or_else(|| unexpected("the duration ceiling overflows"))?;
    match value {
        None => Ok(ceiling),
        Some(value) => match value.to_nanos() {
            Ok(Nanos(n)) if n > 0 => Ok(n.min(ceiling)),
            _ => Err(unexpected(
                "a session duration must be positive and representable in nanoseconds",
            )),
        },
    }
}

pub(crate) fn duration_deadline(
    now: Nanos,
    value: Option<&Quantity>,
    ceiling_ms: u64,
) -> Result<Nanos, EngineError> {
    now.0
        .checked_add(bounded_duration(value, ceiling_ms)?)
        .map(Nanos)
        .ok_or_else(|| unexpected("the session deadline overflows"))
}

fn unique<T: PartialEq>(values: impl IntoIterator<Item = T>) -> bool {
    let mut seen = Vec::new();
    for value in values {
        if seen.contains(&value) {
            return false;
        }
        seen.push(value);
    }
    true
}

fn worst(connection: &SessionConnection, grace_ms: u64) -> Option<u64> {
    connection
        .request_deadline_ms
        .max(T1_MS)
        .checked_add(connection.request_deadline_ms.max(T2_MS))?
        .checked_add(connection.eof_finish_ms?)?
        .checked_add(connection.latency_bound_ms?)?
        .checked_add(grace_ms)
}

impl Session {
    pub(crate) fn new(cx: &Context, description: SessionDescription) -> Result<Self, EngineError> {
        if description.connections.is_empty()
            || description.connections.len() > MAX_CONNECTIONS
            || !unique(description.connections.iter().map(|c| &c.name))
            || !unique(description.devices.iter().map(|d| &d.name))
            || description
                .connections
                .iter()
                .any(|c| c.request_deadline_ms == 0 || c.job.connection != c.name.as_str())
        {
            return Err(unexpected(
                "invalid or duplicate session connections/devices",
            ));
        }
        let mut opened = Vec::new();
        let mut endpoints = Vec::new();
        for device in &description.devices {
            if !description
                .connections
                .iter()
                .any(|c| c.name == device.connection)
                || !unique(device.declared_groups.iter())
                || !unique(device.expected.iter().map(|(key, _)| key))
                || !unique(device.verification.iter().map(|v| &v.capability))
            {
                return Err(unexpected(
                    "invalid device connection or duplicate declarations",
                ));
            }
            for role in &device.roles {
                if Name::new(&role.endpoint).is_none()
                    || role.channels.len() != 1
                    || role.channels[0].is_empty()
                    || opened.iter().any(|r: &OpenedRole| r.role == role.role)
                    || !unique(role.groups.iter())
                    || !unique(role.ratings.iter().map(|r| &r.kind))
                {
                    return Err(unexpected(
                        "a session role must occur once with one channel and unique declarations",
                    ));
                }
                let endpoint = (&device.name, &role.endpoint, &role.channels[0]);
                if endpoints.contains(&endpoint) {
                    return Err(unexpected("two roles share one physical channel"));
                }
                endpoints.push(endpoint);
                let mut checked = role.clone();
                checked
                    .groups
                    .retain(|group| device.declared_groups.contains(group));
                opened.push(checked);
            }
        }
        if opened.len() != cx.fitted.open.len()
            || cx
                .fitted
                .open
                .iter()
                .any(|name| !opened.iter().any(|r| r.role == *name))
        {
            return Err(unexpected(
                "session roles differ from the fitted open roles",
            ));
        }
        // The profile may shorten the engine ceiling, never extend it (17.8).
        bounded_duration(cx.dut.idle_limit.as_ref(), IDLE_LIMIT_MS)?;
        bounded_duration(cx.dut.pause_limit.as_ref(), PAUSE_LIMIT_MS)?;
        let mut devices = Vec::new();
        for device in &description.devices {
            let connection = description
                .connections
                .iter()
                .find(|c| c.name == device.connection)
                .ok_or_else(|| unexpected("device connection missing"))?;
            let budget_ms = worst(connection, 0)
                .filter(|ms| ms.checked_mul(1_000_000).is_some())
                .ok_or_else(|| reason("safety_bound_unknown", device.name.as_str()));
            devices.push(DeviceState {
                identity: SessionIdentity {
                    device: device.name.clone(),
                    state: identity_state(&device.expected, &device.reported),
                    reported: device.reported.clone(),
                },
                description: device.clone(),
                plan: Vec::new(),
                revision: 1,
                stored: false,
                storing: false,
                attempted: false,
                store_until: None,
                generation: 0,
                kicks_enabled: false,
                unavailable: None,
                budget_ms,
            });
        }
        let mut session = Self {
            description,
            devices,
            opened,
            token: None,
            arming: None,
            idle_at: None,
            pause_at: None,
            kick_at: None,
        };
        let order = session.open_order(cx, &[]);
        crate::validate_session_order(
            cx.dut.safe_order.as_deref().unwrap_or(&[]),
            &order,
            &session.bindings(),
        )?;
        session.initial_plans(cx)?;
        session.arrange_plans(&order)?;
        Ok(session)
    }

    fn initial_plans(&mut self, cx: &Context) -> Result<(), EngineError> {
        for role in &self.opened {
            if let SafeFit::Reach { verb, .. } = &cx.role(&role.role)?.safe {
                let device = self
                    .devices
                    .iter_mut()
                    .find(|d| d.description.roles.iter().any(|r| r.role == role.role))
                    .ok_or_else(|| unexpected("safe-plan role has no device"))?;
                device.plan.push(SessionPlanEntry {
                    endpoint: role.endpoint.clone(),
                    channel: role.channels[0].clone(),
                    target: verb.clone(),
                    delay_ms: 0,
                    grace_ms: 0,
                });
            }
        }
        Ok(())
    }

    pub(crate) fn store_plans(
        &mut self,
        now: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        for connection in &self.description.connections {
            if self
                .devices
                .iter()
                .any(|d| d.description.connection == connection.name && d.storing)
            {
                continue;
            }
            if let Some(device) = self.devices.iter_mut().find(|d| {
                d.description.connection == connection.name && !d.attempted && d.budget_ms.is_ok()
            }) {
                device.storing = true;
                device.attempted = true;
                let until = after(now, connection.request_deadline_ms)?;
                device.store_until = Some(until);
                out.push(Effect::Safety(SafetyEffect::StorePlan {
                    device: device.description.name.clone(),
                    revision: device.revision,
                    entries: device.plan.clone(),
                }));
                out.push(Effect::Safety(SafetyEffect::WakeAt { at: until }));
            }
        }
        Ok(())
    }

    /// Save each changed device revision before the guarded call can be issued. Duplicate
    /// targets are coalesced; distinct releases on one channel remain distinct entries.
    pub(crate) fn refresh_plans(
        &mut self,
        cx: &Context,
        held: &[crate::walk::Held],
        energized: &[Name],
        active: Option<(&Name, &Name)>,
    ) -> Result<(), Detail> {
        let previous = self.devices.clone();
        let result = self
            .rebuild_plans(cx, held, energized, active, &previous)
            .map_err(|error| match error {
                EngineError::SafeOrderRefused(refusal) => reason(
                    "safe_plan_unstored",
                    format!("{}: {}", refusal.kind, refusal.subject),
                ),
                EngineError::UnexpectedInput { detail } => reason("safe_plan_unstored", detail),
                other => reason("safe_plan_unstored", format!("{other:?}")),
            })
            .and_then(|()| {
                self.devices
                    .iter()
                    .find_map(|device| device.budget_ms.as_ref().err().cloned())
                    .map_or(Ok(()), Err)
            });
        if result.is_err() {
            self.devices = previous;
        }
        result
    }

    fn rebuild_plans(
        &mut self,
        cx: &Context,
        held: &[crate::walk::Held],
        energized: &[Name],
        active: Option<(&Name, &Name)>,
        previous: &[DeviceState],
    ) -> Result<(), EngineError> {
        for device in &mut self.devices {
            device.plan.clear();
        }
        self.initial_plans(cx)?;
        for holding in held {
            let Some((role, verb)) = holding.safe_entry() else {
                continue;
            };
            let device = self
                .devices
                .iter_mut()
                .find(|d| d.description.roles.iter().any(|r| r.role == *role))
                .ok_or_else(|| unexpected("held role has no device"))?;
            let opened = self
                .opened
                .iter()
                .find(|r| r.role == *role)
                .ok_or_else(|| unexpected("held role was not opened"))?;
            let channel = &opened.channels[0];
            if !device.plan.iter().any(|entry| {
                entry.endpoint == opened.endpoint
                    && entry.channel == *channel
                    && entry.target == *verb
            }) {
                let delay_ms = device
                    .plan
                    .iter()
                    .map(|entry| entry.delay_ms)
                    .min()
                    .unwrap_or(0);
                device.plan.push(SessionPlanEntry {
                    endpoint: opened.endpoint.clone(),
                    channel: channel.clone(),
                    target: verb.clone(),
                    delay_ms,
                    grace_ms: 0,
                });
            }
        }
        if let Some((role, verb)) = active {
            let kind = cx.kind(role)?;
            if matches!(
                kind.verb(verb).and_then(|v| v.timing.as_ref()),
                Some(hbs_catalog::Timing::Uninterruptible)
            ) {
                let device = self
                    .devices
                    .iter_mut()
                    .find(|d| d.description.roles.iter().any(|r| r.role == *role))
                    .ok_or_else(|| unexpected("active role has no device"))?;
                let connection = self
                    .description
                    .connections
                    .iter()
                    .find(|c| c.name == device.description.connection)
                    .ok_or_else(|| unexpected("active device has no connection"))?;
                let opened = self
                    .opened
                    .iter()
                    .find(|r| r.role == *role)
                    .ok_or_else(|| unexpected("active role has no channel"))?;
                for entry in &mut device.plan {
                    if opened.endpoint == entry.endpoint && opened.channels.contains(&entry.channel)
                    {
                        entry.grace_ms = connection.request_deadline_ms;
                    }
                }
            }
        }
        // Recompute start delays with the actual grace of each device. Unknown budgets stay
        // errors and prevent storing/arming; they never become a zero duration.
        self.arrange_plans(&self.open_order(cx, energized))?;
        for (device, previous) in self.devices.iter_mut().zip(previous) {
            if device.plan != previous.plan {
                if device.storing {
                    return Err(unexpected(
                        "a plan cannot change while its old revision is outstanding",
                    ));
                }
                device.revision = device
                    .revision
                    .checked_add(1)
                    .ok_or_else(|| unexpected("safe-plan revision exhausted"))?;
                device.stored = false;
                device.attempted = false;
            }
        }
        Ok(())
    }

    pub(crate) fn open_order(&self, cx: &Context, energized: &[Name]) -> Vec<Name> {
        let mut order = Vec::new();
        for role in cx
            .dut
            .safe_order
            .iter()
            .flatten()
            .chain(energized.iter().rev())
            .chain(cx.fitted.open.iter())
        {
            if self.device(role).is_some() && !order.contains(role) {
                order.push(role.clone());
            }
        }
        order
    }
    /// All entries of a device share their start. Within that device the declared
    /// role order decides entry order, including distinct releases of one channel.
    fn arrange_plans(&mut self, order: &[Name]) -> Result<(), EngineError> {
        crate::validate_safe_order(order, &self.bindings())?;
        let mut start = Some(0_u64);
        let mut placed = Vec::new();
        for role in order {
            let index = self
                .devices
                .iter()
                .position(|d| d.description.roles.iter().any(|r| r.role == *role))
                .ok_or_else(|| unexpected("ordered role has no device"))?;
            let device = &mut self.devices[index];
            if placed.contains(&index)
                || !device.description.roles.iter().any(|r| {
                    r.role == *role
                        && device
                            .plan
                            .iter()
                            .any(|e| r.endpoint == e.endpoint && r.channels.contains(&e.channel))
                })
            {
                continue;
            }
            placed.push(index);
            let connection = self
                .description
                .connections
                .iter()
                .find(|c| c.name == device.description.connection)
                .ok_or_else(|| unexpected("device connection disappeared"))?;
            let grace = device.plan.iter().map(|e| e.grace_ms).max().unwrap_or(0);
            device.budget_ms = worst(connection, grace)
                .filter(|ms| ms.checked_mul(1_000_000).is_some())
                .ok_or_else(|| reason("safety_bound_unknown", device.description.name.as_str()));
            device.plan.sort_by_key(|entry| {
                order.iter().position(|name| {
                    device.description.roles.iter().any(|r| {
                        r.role == *name
                            && r.endpoint == entry.endpoint
                            && r.channels.contains(&entry.channel)
                    })
                })
            });
            if let Some(delay) = start.filter(|ms| ms.checked_mul(1_000_000).is_some()) {
                for entry in &mut device.plan {
                    entry.delay_ms = delay;
                }
            } else {
                device.budget_ms = Err(reason(
                    "safety_bound_unknown",
                    "cumulative delay is unknown",
                ));
            }
            start = start.and_then(|s| {
                device
                    .budget_ms
                    .as_ref()
                    .ok()
                    .and_then(|budget| s.checked_add(*budget))
            });
        }
        Ok(())
    }

    fn bindings(&self) -> Vec<crate::SafeOrderBinding> {
        self.devices
            .iter()
            .flat_map(|device| {
                device
                    .description
                    .roles
                    .iter()
                    .map(|role| crate::SafeOrderBinding {
                        role: role.role.clone(),
                        device: device.description.name.as_str().to_owned(),
                        connection: device.description.connection.as_str().to_owned(),
                    })
            })
            .collect()
    }

    pub(crate) fn stored(
        &mut self,
        name: &Name,
        revision: u64,
        outcome: &ExchangeOutcome,
    ) -> Result<(), EngineError> {
        let device = self
            .devices
            .iter_mut()
            .find(|d| d.description.name == *name)
            .ok_or_else(|| unexpected("safe-plan reply names no device"))?;
        if !device.storing || device.revision != revision {
            return Err(unexpected(
                "safe-plan reply is not for the pending revision",
            ));
        }
        device.storing = false;
        device.store_until = None;
        device.stored = matches!(outcome, ExchangeOutcome::Done);
        Ok(())
    }

    pub(crate) fn device(&self, role: &Name) -> Option<&DeviceState> {
        self.devices
            .iter()
            .find(|d| d.description.roles.iter().any(|r| r.role == *role))
    }

    pub(crate) fn has_group(&self, device: &SessionDevice, group: &str) -> bool {
        device.roles.iter().any(|role| {
            self.opened
                .iter()
                .any(|r| r.role == role.role && r.groups.iter().any(|g| g.as_str() == group))
        })
    }

    pub(crate) fn check_identities(&self) -> Result<(), Detail> {
        if let Some(state) = self
            .devices
            .iter()
            .find(|state| matches!(state.identity.state, IdentityState::Mismatched { .. }))
        {
            return Err(reason("identity_mismatch", state.description.name.as_str()));
        }
        Ok(())
    }

    pub(crate) fn check_arm(&self, cx: &Context, request: &ArmRequest) -> Result<(), Detail> {
        if request.fingerprint != self.description.fingerprint {
            return Err(reason(
                "fingerprint_mismatch",
                "request differs from current safety fingerprint",
            ));
        }
        if !request.human_requested && request.permit.is_none() {
            return Err(reason(
                "arm_authority_missing",
                "no human request or permit",
            ));
        }
        for approvals in [
            &request.approve_unreadable_protection,
            &request.approve_unverified_safety,
        ] {
            if !unique(approvals.iter())
                || approvals
                    .iter()
                    .any(|name| !self.devices.iter().any(|d| d.description.name == *name))
            {
                return Err(reason(
                    "device_approval_missing",
                    "approval list names duplicate or unopened devices",
                ));
            }
        }
        self.check_identities()?;
        for state in &self.devices {
            let device = &state.description;
            if !matches!(device.pack_state, PackState::Product | PackState::Enabled) {
                return Err(reason(
                    "pack_not_allowed",
                    format!("{}: {}", device.name.as_str(), device.pack_state.as_str()),
                ));
            }
            if let Err(detail) = &state.budget_ms {
                return Err(detail.clone());
            }
            if !state.stored {
                return Err(reason("safe_plan_unstored", device.name.as_str()));
            }
            if !device.protection_readback
                && !request.approve_unreadable_protection.contains(&device.name)
            {
                return Err(reason(
                    "device_approval_missing",
                    format!("{}: protection readback unavailable", device.name.as_str()),
                ));
            }
            if !device.safety_verified()
                && !request.approve_unverified_safety.contains(&device.name)
            {
                return Err(reason(
                    "device_approval_missing",
                    format!(
                        "{}: safety/EOF verification unavailable",
                        device.name.as_str()
                    ),
                ));
            }
        }
        for connection in &self.description.connections {
            if self
                .devices
                .iter()
                .filter(|d| {
                    d.description.connection == connection.name
                        && self.has_group(&d.description, "watchdog")
                })
                .count()
                > MAX_KICK_DEVICES_PER_CONNECTION
            {
                return Err(reason("kick_capacity", connection.name.as_str()));
            }
        }
        if let Some(permit) = &request.permit {
            let binding = &permit.binding;
            if binding.fingerprint != self.description.fingerprint
                || binding.bench != self.description.bench
                || binding.profile != self.description.profile
                || binding
                    .test_bundle
                    .as_ref()
                    .is_some_and(|bundle| Some(bundle) != self.description.test_bundle.as_ref())
                || !unique(binding.identities.iter().map(|i| &i.device))
                || binding.identities.len() != self.devices.len()
                || self
                    .devices
                    .iter()
                    .any(|d| !binding.identities.contains(&d.identity))
            {
                return Err(reason("permit_binding_mismatch", permit.name.as_str()));
            }
            if request.utc_seconds >= permit.expires_utc {
                return Err(reason("permit_expired", permit.name.as_str()));
            }
            let energized =
                energizing_roles(cx).map_err(|e| reason("permit_plan_unfit", format!("{e:?}")))?;
            if !permit.without_watchdog
                && self.devices.iter().any(|d| {
                    d.description
                        .roles
                        .iter()
                        .any(|r| energized.contains(&r.role))
                        && !self.has_group(&d.description, "watchdog")
                })
            {
                return Err(reason("permit_watchdog_missing", permit.name.as_str()));
            }
        }
        Ok(())
    }

    pub(crate) fn armed(&self) -> bool {
        self.token.is_some()
    }

    pub(crate) fn arm_complete(
        &mut self,
        idle: bool,
        cx: &Context,
        now: Nanos,
        checks: Detail,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        self.idle_at = idle
            .then(|| duration_deadline(now, cx.dut.idle_limit.as_ref(), IDLE_LIMIT_MS))
            .transpose()?;
        self.invalidate_all()?;
        self.token = Some(ArmToken);
        self.arming = None;
        out.push(Effect::Record(EventBody::Arm(ArmEvent {
            state: ArmState::Armed,
            reason: Some(checks),
            at: now,
            clock: cx.clock(),
        })));
        if let Some(at) = [self.idle_at, self.kick_at].into_iter().flatten().min() {
            out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
        }
        Ok(())
    }

    pub(crate) fn revoke(
        &mut self,
        cx: &Context,
        now: Nanos,
        why: RevocationReason,
        out: &mut Vec<Effect>,
    ) {
        if self.token.take().is_some() {
            out.push(Effect::Record(EventBody::Arm(ArmEvent {
                state: ArmState::Disarmed,
                reason: Some(Detail {
                    kind: why.as_str().to_owned(),
                    text: None,
                }),
                at: now,
                clock: cx.clock(),
            })));
        }
        self.idle_at = None;
        self.pause_at = None;
        self.stop_kicks();
    }

    pub(crate) fn stop_kicks(&mut self) {
        self.kick_at = None;
        for device in &mut self.devices {
            device.kicks_enabled = false;
        }
    }

    pub(crate) fn start_watchdog_kicks(
        &mut self,
        role: &Name,
        now: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let device = self
            .devices
            .iter_mut()
            .find(|d| d.description.roles.iter().any(|r| r.role == *role))
            .ok_or_else(|| unexpected("watchdog role names no device"))?;
        if !device.kicks_enabled {
            device.kicks_enabled = true;
            out.push(Effect::Safety(SafetyEffect::Kick {
                device: device.description.name.clone(),
            }));
            if self.kick_at.is_none() {
                let at = after(now, KICK_PERIOD_MS)?;
                self.kick_at = Some(at);
                out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
            }
        }
        Ok(())
    }

    pub(crate) fn invalidate_all(&mut self) -> Result<(), EngineError> {
        for device in &mut self.devices {
            device.generation = device
                .generation
                .checked_add(1)
                .ok_or_else(|| unexpected("device freshness generation exhausted"))?;
        }
        Ok(())
    }

    pub(crate) fn fingerprint(&mut self, next: Digest) -> bool {
        if next == self.description.fingerprint {
            false
        } else {
            self.description.fingerprint = next;
            true
        }
    }

    pub(crate) fn permitted(&self, role: &Name, effect: EffectClass) -> bool {
        self.device(role).is_some()
            && (matches!(effect, EffectClass::Observe | EffectClass::DeEnergize) || self.armed())
    }
}

/// Inspect the declarations of every selected invocation and implicit release; the plan
/// supplies names, never an effect assertion trusted by the guard.
pub(crate) fn power_effect(effect: EffectClass) -> bool {
    matches!(
        effect,
        EffectClass::Energize | EffectClass::Unguarded | EffectClass::Destructive
    )
}

fn energizing_roles(cx: &Context) -> Result<Vec<Name>, EngineError> {
    selected_power_roles(cx, cx.script()?)
}
pub(crate) fn selected_power_roles(
    cx: &Context,
    script: &hbs_plan::RunnablePlan,
) -> Result<Vec<Name>, EngineError> {
    let plan = script.plan();
    let mut pending = Vec::new();
    for scope in plan.scopes() {
        if scope.tests.clone().any(|index| {
            script.selected().contains(&index)
                && plan.tests().get(index).is_some_and(|t| t.skip.is_none())
        }) {
            pending.extend(scope.setup.iter());
            pending.extend(scope.teardown.iter());
        }
    }
    for index in script.selected() {
        let test = plan
            .tests()
            .get(*index)
            .ok_or_else(|| unexpected("selected test missing"))?;
        if test.skip.is_none() {
            pending.extend(test.setup.iter());
            pending.extend(test.body.iter());
            pending.extend(test.teardown.iter());
        }
    }
    let mut roles = Vec::new();
    while let Some(node) = pending.pop() {
        use hbs_plan::PlanNodeKind;
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                let kind = cx.kind(&invoke.role)?;
                let position = cx.role(&invoke.role)?.position.as_ref();
                let verb = kind
                    .verb(&invoke.verb)
                    .ok_or_else(|| unexpected("selected verb missing"))?;
                let effect = kind.effect_of(&invoke.verb, position);
                let product = cx
                    .registry
                    .pack_of_type(&kind.id)
                    .is_some_and(|pack| pack.state == PackState::Product);
                let released = verb
                    .released_by
                    .as_ref()
                    .and_then(|release| kind.effect_of(release, position));
                if (!product
                    || invoke.vendor.is_some()
                    || [effect, released].into_iter().flatten().any(power_effect))
                    && !roles.contains(&invoke.role)
                {
                    roles.push(invoke.role.clone());
                }
            }
            PlanNodeKind::Step(step) => pending.extend(step.nodes.iter()),
            PlanNodeKind::Call(call) => pending.extend(call.nodes.iter()),
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
                pending.extend(nodes.iter())
            }
            _ => {}
        }
    }
    for role in &cx.fitted.open {
        if let SafeFit::Reach { verb, .. } = &cx.role(role)?.safe
            && cx
                .kind(role)?
                .effect_of(verb, cx.role(role)?.position.as_ref())
                .is_some_and(power_effect)
            && !roles.contains(role)
        {
            roles.push(role.clone());
        }
    }
    Ok(roles)
}

impl SessionDevice {
    pub(crate) fn safety_verified(&self) -> bool {
        self.verification.iter().any(|v| {
            v.capability == Capability::SafetyEof && v.level == VerificationLevel::SelfSimulated
        })
    }
}
