//! Last accepted plans, declared-device validation and the common safety round.
use crate::{AdapterError, AdapterLimits, Device, DeviceError, SafeItemOutcome, SafeScope};
use hbs_wire::{
    Known,
    device::{
        DeviceOpened, ErrorKind, SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored,
        SafeReason, SafeReasonKind,
    },
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(crate) struct OpenedPlan {
    pub(crate) opened: DeviceOpened,
    pub(crate) plan: Option<SafePlan>,
}

#[derive(Clone)]
pub struct SavedPlans {
    pub(crate) devices: Vec<OpenedPlan>,
    limits: AdapterLimits,
    round: Cell<Option<Instant>>,
}

impl Default for SavedPlans {
    fn default() -> Self {
        Self {
            devices: Vec::new(),
            limits: crate::PRODUCT_LIMITS,
            round: Cell::new(None),
        }
    }
}

pub(crate) fn rejected(kind: ErrorKind, detail: impl Into<String>) -> AdapterError {
    AdapterError::Device(DeviceError {
        kind,
        detail: Some(detail.into()),
        received: None,
    })
}

pub(crate) fn validate_limits(limits: AdapterLimits, now: Instant) -> Result<(), AdapterError> {
    if limits.eof_deadline_ms == 0
        || limits.latency_bound_ms == 0
        || limits.latency_bound_ms > limits.eof_deadline_ms
        || now
            .checked_add(Duration::from_millis(limits.eof_deadline_ms))
            .is_none()
    {
        return Err(AdapterError::InvalidLimits);
    }
    Ok(())
}

pub(crate) fn grace_for(entries: &[SafePlanEntry], endpoint: &str, channel: Option<&str>) -> u64 {
    entries
        .iter()
        .filter(|item| item.endpoint == endpoint && channel == Some(item.channel.as_str()))
        .map(|item| item.grace_ms)
        .max()
        .unwrap_or(0)
}

impl SavedPlans {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limits(limits: AdapterLimits) -> Result<Self, AdapterError> {
        validate_limits(limits, Instant::now())?;
        Ok(Self {
            limits,
            ..Self::default()
        })
    }

    /// Called only after a successful open. Removal and reopening establish a new order.
    pub fn opened(&mut self, opened: &DeviceOpened) -> Result<(), AdapterError> {
        if self.devices.len() >= crate::MAX_DEVICES {
            return Err(rejected(
                ErrorKind::OutOfRange,
                "opened device capacity reached",
            ));
        }
        if self
            .devices
            .iter()
            .any(|device| device.opened.device == opened.device)
        {
            return Err(rejected(ErrorKind::Rejected, "device id is already open"));
        }
        self.devices.push(OpenedPlan {
            opened: opened.clone(),
            plan: None,
        });
        self.close_round();
        Ok(())
    }

    pub fn closed(&mut self, device: &str) -> Result<(), AdapterError> {
        let index = self.index(device)?;
        self.devices.remove(index);
        self.close_round();
        Ok(())
    }

    pub fn close_round(&self) {
        self.round.set(None);
    }

    pub(crate) fn begin_round(&self, now: Instant) -> Instant {
        match self.round.get() {
            Some(started) => started,
            None => {
                self.round.set(Some(now));
                now
            }
        }
    }

    pub(crate) fn adopt_round(&self, origin: Instant) {
        self.round.set(Some(origin));
    }

    fn index(&self, device: &str) -> Result<usize, AdapterError> {
        self.devices
            .iter()
            .position(|entry| entry.opened.device == device)
            .ok_or_else(|| rejected(ErrorKind::Rejected, format!("device is not open: {device}")))
    }

    /// Commit only after shape, declared endpoint/channel, bound and driver-declaration
    /// checks all pass. The old revision is unchanged on every failure.
    pub fn store(
        &mut self,
        plan: &SafePlan,
        driver: &dyn Device,
    ) -> Result<SafePlanStored, AdapterError> {
        let index = self.index(&plan.device)?;
        // A session entry stops a session, and this runtime holds none: its target is no verb to
        // call, and a plan stored without it would leave the session running. The whole plan is
        // refused, so the host does not start the session it was to stop (ADR 0061 decision 6).
        if let Some(entry) = plan.plan.iter().find(|entry| entry.session_id.is_some()) {
            return Err(rejected(
                ErrorKind::Unsupported,
                format!(
                    "safe plan entry stops a session, which this adapter does not hold: {}",
                    entry.target
                ),
            ));
        }
        let opened = &self.devices[index];
        if opened
            .plan
            .as_ref()
            .is_some_and(|previous| plan.revision <= previous.revision)
        {
            return Err(rejected(
                ErrorKind::OutOfRange,
                "safe plan revision did not increase",
            ));
        }
        if plan.plan.len() > crate::MAX_SAFE_ITEMS_PER_DEVICE {
            return Err(rejected(
                ErrorKind::OutOfRange,
                "safe plan item capacity exceeded",
            ));
        }
        for item in &plan.plan {
            let endpoint = opened
                .opened
                .endpoints
                .iter()
                .find(|endpoint| endpoint.id == item.endpoint)
                .ok_or_else(|| {
                    rejected(
                        ErrorKind::Rejected,
                        format!("safe endpoint was not opened: {}", item.endpoint),
                    )
                })?;
            if !endpoint.channels.contains(&item.channel) {
                return Err(rejected(
                    ErrorKind::Rejected,
                    format!("safe channel was not opened: {}", item.channel),
                ));
            }
            let wait = item.delay_ms.max(item.grace_ms);
            if wait
                .checked_add(self.limits.latency_bound_ms)
                .is_none_or(|total| total >= self.limits.eof_deadline_ms)
            {
                return Err(rejected(
                    ErrorKind::OutOfRange,
                    "safe delay or grace leaves no time before the declared EOF deadline",
                ));
            }
        }
        driver
            .validate_safe_plan(plan)
            .map_err(AdapterError::Device)?;
        self.devices[index].plan = Some(plan.clone());
        self.close_round();
        Ok(SafePlanStored {
            stored: plan.revision,
        })
    }

    pub(crate) fn allows_read(&self, call: &hbs_wire::device::Invoke) -> bool {
        call.args.is_empty()
            && self
                .devices
                .iter()
                .find(|d| d.opened.device == call.device)
                .and_then(|d| d.plan.as_ref())
                .is_some_and(|p| {
                    p.plan.iter().any(|item| {
                        item.endpoint == call.endpoint
                            && call.channel.as_deref() == Some(item.channel.as_str())
                    })
                })
    }

    pub(crate) fn entries(
        &self,
        scope: &SafeScope,
    ) -> Result<Vec<(usize, usize, SafePlanEntry)>, AdapterError> {
        let selected = match scope {
            SafeScope::AllOpened => None,
            SafeScope::Device(id) => Some(self.index(id)?),
        };
        if let Some(index) = selected
            && self.devices[index].plan.is_none()
        {
            return Err(rejected(
                ErrorKind::Rejected,
                "no safety plan was stored for the device",
            ));
        }
        let mut entries = Vec::new();
        for (device_index, device) in self.devices.iter().enumerate() {
            if selected.is_some_and(|selected| selected != device_index) {
                continue;
            }
            if let Some(plan) = &device.plan {
                for (item_index, item) in plan.plan.iter().enumerate() {
                    entries.push((device_index, item_index, item.clone()));
                }
            }
        }
        entries.sort_by_key(|(device, index, entry)| (entry.delay_ms, *device, *index));
        Ok(entries)
    }

    /// Used for explicit safe and EOF. It is called only when the IO worker owns the
    /// device again; the independent dispatcher handles a pending invoke's grace/cancel.
    pub fn execute(
        &self,
        scope: SafeScope,
        driver: &mut dyn Device,
        deadline: Instant,
    ) -> Result<Vec<(String, SafeDone)>, AdapterError> {
        self.execute_observed(
            scope,
            driver,
            &crate::safety::SafetyRun::new(deadline),
            |_| {},
        )
    }

    pub(crate) fn execute_observed(
        &self,
        scope: SafeScope,
        driver: &mut dyn Device,
        run: &crate::safety::SafetyRun,
        mut observed: impl FnMut(crate::safety::Trace),
    ) -> Result<Vec<(String, SafeDone)>, AdapterError> {
        let entries = self.entries(&scope)?;
        let origin = self.begin_round(Instant::now());
        let mut replies: Vec<_> = self
            .devices
            .iter()
            .enumerate()
            .filter(|(_, device)| match &scope {
                SafeScope::AllOpened => true,
                SafeScope::Device(id) => device.opened.device == *id,
            })
            .map(|(index, device)| (index, device.opened.device.clone(), Vec::new()))
            .collect();
        for (device_index, item_index, item) in entries {
            let device = &self.devices[device_index].opened.device;
            let due = item_due(origin, item.delay_ms)?;
            let deadline = run.wait(due)?;
            let outcome = if Instant::now() >= deadline {
                SafeItemOutcome::NotCommanded(SafeReason {
                    kind: Known::Known(SafeReasonKind::Io),
                    detail: Some("deadline before safety item".into()),
                })
            } else {
                driver.safe_item(device, &item, deadline)
            };
            observed(crate::safety::Trace {
                device: device.clone(),
                index: item_index,
                item: item.clone(),
                outcome: outcome.clone(),
            });
            let (commanded, reason) = match outcome {
                SafeItemOutcome::AlreadyAtTarget => (false, None),
                SafeItemOutcome::Commanded => (true, None),
                SafeItemOutcome::CommandedWithReason(reason) => (true, Some(reason)),
                SafeItemOutcome::NotCommanded(reason) => (false, Some(reason)),
            };
            if let Some((_, _, channels)) = replies
                .iter_mut()
                .find(|(index, _, _)| *index == device_index)
            {
                channels.push((
                    item_index,
                    SafeChannel {
                        endpoint: item.endpoint,
                        channel: item.channel,
                        commanded,
                        reason,
                    },
                ));
            }
        }
        Ok(replies
            .into_iter()
            .map(|(_, device, mut channels)| {
                channels.sort_by_key(|(index, _)| *index);
                (
                    device,
                    SafeDone {
                        channels: channels.into_iter().map(|(_, channel)| channel).collect(),
                        // No stored plan has a session entry (`store`).
                        sessions: None,
                    },
                )
            })
            .collect())
    }
}

pub(crate) fn item_due(origin: Instant, delay_ms: u64) -> Result<Instant, AdapterError> {
    origin
        .checked_add(Duration::from_millis(delay_ms))
        .ok_or(AdapterError::InvalidLimits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grace_matches_only_the_active_endpoint_channel_and_delay_order_breaks_ties_by_open_then_item()
     {
        let item = |channel: &str, delay, grace| SafePlanEntry {
            endpoint: "supply".into(),
            channel: channel.into(),
            target: "off".into(),
            delay_ms: delay,
            grace_ms: grace,
            session_id: None,
        };
        let entries = vec![item("a", 20, 500), item("b", 10, 1000)];
        assert_eq!(grace_for(&entries, "supply", Some("a")), 500);
        assert_eq!(grace_for(&entries, "supply", None), 0);
        assert_eq!(grace_for(&entries, "other", Some("a")), 0);
        let mut plans = SavedPlans::new();
        for id in ["EXAMPLE2", "EXAMPLE1"] {
            plans.devices.push(OpenedPlan {
                opened: DeviceOpened {
                    device: id.into(),
                    identity: None,
                    endpoints: Vec::new(),
                    sent: Vec::new(),
                    received: None,
                    control_lines: None,
                },
                plan: Some(SafePlan {
                    device: id.into(),
                    revision: 1,
                    plan: vec![item("a", 20, 500), item("b", 10, 1000), item("a", 10, 500)],
                }),
            });
        }
        let ordered: Vec<_> = plans
            .entries(&SafeScope::AllOpened)
            .unwrap()
            .into_iter()
            .map(|(device, item, _)| (device, item))
            .collect();
        assert_eq!(ordered, [(0, 1), (0, 2), (1, 1), (1, 2), (0, 0), (1, 0)]);
    }

    #[test]
    fn one_round_origin_survives_two_devices_and_a_second_request_until_explicitly_closed() {
        // Hand times match safety-round.cases; no real waiting or sampled elapsed time.
        let base = Instant::now();
        let at = |ms| base + Duration::from_millis(ms);
        let plans = SavedPlans::new();
        assert_eq!(plans.begin_round(at(100)), at(100));
        assert_eq!(
            plans.begin_round(at(400)) + Duration::from_millis(1000),
            at(1100)
        );
        assert_eq!(
            (plans.begin_round(at(1500)) + Duration::from_millis(1000)).max(at(1500)),
            at(1500)
        );
        // kick/cancel/credit do not close the round; a normal device request does.
        plans.close_round();
        assert_eq!(
            plans.begin_round(at(1300)) + Duration::from_millis(1000),
            at(2300)
        );
        assert_eq!(plans.begin_round(at(1700)), at(1300)); // EOF in the same round
        plans.close_round();
        assert_eq!(plans.begin_round(at(2000)), at(2000)); // EOF starts a fresh round
    }

    #[test]
    fn limits_refuse_zero_inverted_and_unrepresentable_deadlines() {
        let now = Instant::now();
        for limits in [
            AdapterLimits {
                eof_deadline_ms: 0,
                latency_bound_ms: 1,
            },
            AdapterLimits {
                eof_deadline_ms: 1,
                latency_bound_ms: 0,
            },
            AdapterLimits {
                eof_deadline_ms: 1,
                latency_bound_ms: 2,
            },
        ] {
            assert_eq!(
                validate_limits(limits, now),
                Err(AdapterError::InvalidLimits)
            );
        }
        assert_eq!(validate_limits(crate::PRODUCT_LIMITS, now), Ok(()));
        // Instant's representable range is platform-defined. Inject a base at its last
        // representable whole second instead of assuming that u64 milliseconds overflow.
        let (mut lower, mut upper) = (0_u64, u64::MAX);
        while lower < upper {
            let distance = upper - lower;
            let middle = lower + distance / 2 + distance % 2;
            if now.checked_add(Duration::from_secs(middle)).is_some() {
                lower = middle;
            } else {
                upper = middle - 1;
            }
        }
        let last = now.checked_add(Duration::from_secs(lower)).unwrap();
        assert_eq!(
            validate_limits(crate::PRODUCT_LIMITS, last),
            Err(AdapterError::InvalidLimits)
        );
    }
}
