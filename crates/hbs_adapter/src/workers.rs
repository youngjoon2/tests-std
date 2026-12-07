//! Blocking callbacks are owned by separate bounded workers, never by the EOF dispatcher.
use crate::{
    AdapterError, AdapterExit, Device, DeviceControl, DeviceError, SafeScope, SavedPlans, codec,
    dispatch::Dispatch,
    safety::{SafetyRun, Trace},
};
use hbs_rpc::{Id, RawValue};
use hbs_schema::{ClockName, TimeInterval};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::{
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    time::Instant,
};

pub(crate) type Reply = Result<Box<RawValue>, DeviceError>;
pub(crate) enum Completion {
    Io(IoDone),
    Control { id: Option<Id>, result: Reply },
    Trace(Trace),
    Written,
    Diagnostic(Result<(), String>),
    Malformed(String),
    Notice(String),
}
pub(crate) enum Operation {
    Discover(device::DiscoveryQuery),
    Open(device::DeviceOpen),
    Store(device::SafePlan),
    Invoke {
        call: device::Invoke,
        safe_only: bool,
    },
    Safe {
        scope: SafeScope,
        exclude: Vec<String>,
        origin: Instant,
        run: Arc<SafetyRun>,
    },
    Subscribe {
        request: device::Subscribe,
        subscription: String,
    },
    Close(String),
    CloseAll,
}
pub(crate) struct Job {
    pub(crate) operation: Operation,
    pub(crate) deadline: Instant,
}
pub(crate) struct IoDone {
    pub(crate) result: Reply,
    pub(crate) plans: SavedPlans,
    pub(crate) safe: Option<Vec<(String, device::SafeDone)>>,
    pub(crate) opened: Option<String>,
}
pub(crate) enum Control {
    Cancel(String),
    Kick(String, Instant),
    Health(Id, String, Instant),
    Tunnel(device::TunnelRead, Instant),
}

pub(crate) fn spawn(
    name: &str,
    dispatch: &Arc<Dispatch<Completion>>,
    work: impl FnOnce() + Send + 'static,
) -> Result<(), AdapterError> {
    let failed = dispatch.clone();
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).is_err() {
                failed.lose(AdapterExit::Io, "adapter worker panicked", Instant::now());
            }
        })
        .map(|_| ())
        .map_err(|error| AdapterError::Io {
            detail: format!("start {name}: {error}"),
        })
}

pub(crate) fn io(
    mut device: impl Device,
    mut plans: SavedPlans,
    dispatch: &Arc<Dispatch<Completion>>,
) -> Result<SyncSender<Job>, AdapterError> {
    let (send, receive) = mpsc::sync_channel::<Job>(1);
    let shared = dispatch.clone();
    spawn("adapter-io", dispatch, move || {
        while let Ok(job) = receive.recv() {
            let mut opened = None;
            let mut safe = None;
            let result = match job.operation {
                Operation::Safe {
                    scope,
                    exclude,
                    origin,
                    run,
                } => {
                    let mut selected = plans.clone();
                    selected
                        .devices
                        .retain(|entry| !exclude.contains(&entry.opened.device));
                    selected.adopt_round(origin);
                    match selected.execute_observed(scope, &mut device, &run, |trace| {
                        shared.complete(Completion::Trace(trace))
                    }) {
                        Ok(done) => {
                            safe = Some(done);
                            codec::encode(&device::Empty {})
                        }
                        Err(error) => Err(codec::adapter(error)),
                    }
                }
                Operation::CloseAll => {
                    let mut failures = Vec::new();
                    let ids: Vec<_> = plans
                        .devices
                        .iter()
                        .map(|entry| entry.opened.device.clone())
                        .collect();
                    for id in ids {
                        if Instant::now() >= job.deadline {
                            failures.push(format!("close deadline: {id}"));
                            break;
                        }
                        match device.close(&id) {
                            Ok(()) => {
                                if let Err(error) = plans.closed(&id) {
                                    failures.push(format!("{error:?}"));
                                }
                            }
                            Err(error) => failures.push(format!("close {id}: {error:?}")),
                        }
                    }
                    if failures.is_empty() {
                        codec::encode(&device::Empty {})
                    } else {
                        Err(codec::error(ErrorKind::Io, failures.join("; ")))
                    }
                }
                operation if Instant::now() >= job.deadline => {
                    drop(operation);
                    Err(codec::error(
                        ErrorKind::NotSent,
                        "deadline before device callback",
                    ))
                }
                Operation::Discover(query) => device
                    .discover(&query, job.deadline)
                    .and_then(|result| codec::encode(&result)),
                Operation::Open(request) => {
                    device.open(&request, job.deadline).and_then(|result| {
                        plans.opened(&result).map_err(codec::adapter)?;
                        opened = Some(result.device.clone());
                        codec::encode(&result)
                    })
                }
                Operation::Store(plan) => plans
                    .store(&plan, &device)
                    .map_err(codec::adapter)
                    .and_then(|result| codec::encode(&result)),
                Operation::Invoke { call, safe_only } => {
                    if safe_only && !(plans.allows_read(&call) && device.declares_safe_read(&call))
                    {
                        Err(codec::error(
                            ErrorKind::Rejected,
                            "safe_only requires a declared argument-free reading on a saved plan channel",
                        ))
                    } else {
                        invoke(&mut device, &call, job.deadline)
                    }
                }
                Operation::Subscribe {
                    request,
                    subscription,
                } => device
                    .subscribe(&request, &subscription, job.deadline)
                    .and_then(|()| codec::encode(&device::Subscribed { subscription })),
                Operation::Close(id) => device
                    .close(&id)
                    .and_then(|()| plans.closed(&id).map_err(codec::adapter))
                    .and_then(|()| codec::encode(&device::Empty {})),
            };
            shared.complete(Completion::Io(IoDone {
                result,
                plans: plans.clone(),
                safe,
                opened,
            }));
        }
    })?;
    Ok(send)
}

fn invoke(device: &mut dyn Device, call: &device::Invoke, deadline: Instant) -> Reply {
    let start = crate::stamp().map_err(codec::adapter)?;
    let result = device.invoke(call, deadline);
    if Instant::now() >= deadline {
        return Err(codec::error(
            ErrorKind::OutcomeUnknown,
            "device callback returned after its deadline",
        ));
    }
    let end = crate::stamp().map_err(codec::adapter)?;
    if end.nanos() < start.nanos() {
        return Err(codec::error(
            ErrorKind::Io,
            "adapter clock went backwards during invoke",
        ));
    }
    let result = result?;
    let interval = TimeInterval {
        earliest: Some(start.nanos()),
        latest: end.nanos(),
    };
    let values = result
        .values
        .into_iter()
        .map(|returned| {
            (
                returned.name,
                device::ValueOut {
                    value: returned.value.value,
                    unit: returned.value.unit,
                    kind: returned.value.kind,
                    origin: Known::Known(returned.origin),
                    t: interval,
                    clock: Known::Known(ClockName::Adapter),
                },
            )
        })
        .collect();
    codec::encode(&device::Invoked {
        outcome: Known::Known(result.outcome),
        values,
        basis: None,
        artifacts: None,
    })
}

pub(crate) fn control(
    control: Arc<dyn DeviceControl>,
    dispatch: &Arc<Dispatch<Completion>>,
) -> Result<ControlSender, AdapterError> {
    let (send, receive) = control_queue::channel();
    // Fixed independent lanes: a health query must not wait for tunnel input queued
    // behind itself, and neither may prevent cancellation or a declared watchdog kick.
    for lane in 0..4 {
        let control = Arc::clone(&control);
        let receive = Arc::clone(&receive);
        let shared = dispatch.clone();
        spawn("adapter-control", dispatch, move || {
            while let Some(job) = receive.next_lane(&shared, lane) {
                let (id, result) = match job {
                    Control::Cancel(call) => (
                        None,
                        control
                            .cancel(&call)
                            .and_then(|()| codec::encode(&device::Empty {})),
                    ),
                    Control::Kick(device, deadline) => (
                        None,
                        control
                            .kick(&device, deadline)
                            .and_then(|()| codec::encode(&device::Empty {})),
                    ),
                    Control::Tunnel(input, deadline) => (
                        None,
                        control
                            .tunnel_read(&input, deadline)
                            .and_then(|()| codec::encode(&device::Empty {})),
                    ),
                    Control::Health(id, device, deadline) => {
                        let result = match control.health(&device, deadline) {
                            Err(error) if error.kind == ErrorKind::Unsupported => {
                                let error = codec::render(&error);
                                error.and_then(|error| {
                                    codec::encode(&device::HealthDone {
                                        status: Known::Known(device::HealthStatus::Unknown),
                                        detail: Some(error.data.detail.unwrap_or_else(|| {
                                            "driver does not support health".into()
                                        })),
                                    })
                                })
                            }
                            Ok(health) => codec::encode(&health),
                            Err(error) => Err(error),
                        };
                        (Some(id), result)
                    }
                };
                if id.is_none()
                    && let Err(error) = &result
                {
                    shared.lose(
                        AdapterExit::Io,
                        format!("device control: {error:?}"),
                        Instant::now(),
                    );
                }
                shared.complete(Completion::Control { id, result });
            }
        })?;
    }
    Ok(send)
}

mod control_queue;
pub(crate) use control_queue::ControlSender;
