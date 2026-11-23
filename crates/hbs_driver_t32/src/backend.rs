use crate::target::Target;
use hbs_adapter::{
    CallOutput, Device, DeviceControl, DeviceError, OutputSender, SafeItemOutcome,
    debugger::{endpoint, failure, unsupported, validate_item},
};
use hbs_bench::DriverDecl;
use hbs_files::executable_pack::Files;
use hbs_transport::t32::{ApiError, RemoteApi};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

pub fn remote(e: ApiError) -> DeviceError {
    failure(
        ErrorKind::OutcomeUnknown,
        format!("TRACE32 Remote API: {e:?}"),
    )
}
#[derive(Default)]
pub struct Control {
    active: Mutex<Option<(String, bool)>>,
    changed: Condvar,
}
impl Control {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Option<(String, bool)>>, DeviceError> {
        self.active
            .lock()
            .map_err(|_| failure(ErrorKind::Io, "debugger cancellation state poisoned"))
    }
    pub fn check(&self, end: Instant) -> Result<(), DeviceError> {
        if Instant::now() >= end
            || self
                .lock()?
                .as_ref()
                .is_some_and(|(_, cancelled)| *cancelled)
        {
            return Err(failure(
                ErrorKind::OutcomeUnknown,
                "debugger operation cancelled or deadline elapsed",
            ));
        }
        Ok(())
    }
    pub fn next_sample(&self, end: Instant) -> Result<(), DeviceError> {
        let guard = self.lock()?;
        let budget = end
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(100));
        let (guard, _) = self
            .changed
            .wait_timeout_while(guard, budget, |active| {
                active.as_ref().is_some_and(|(_, cancelled)| !*cancelled)
            })
            .map_err(|_| failure(ErrorKind::Io, "debugger cancellation state poisoned"))?;
        drop(guard);
        self.check(end)
    }
}
impl DeviceControl for Control {
    fn cancel(&self, id: &str) -> Result<(), DeviceError> {
        if let Some((active, cancelled)) = self.lock()?.as_mut()
            && active == id
        {
            *cancelled = true;
            self.changed.notify_all();
        }
        Ok(())
    }
    fn kick(&self, _: &str, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported("no independent debugger watchdog"))
    }
    fn health(&self, _: &str, _: Instant) -> Result<device::HealthDone, DeviceError> {
        Err(unsupported("no independent debugger health reply"))
    }
    fn tunnel_read(&self, _: &device::TunnelRead, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported("TRACE32 uses its selected TCP channel"))
    }
}

pub struct Opened {
    pub id: String,
    pub api: RemoteApi,
    pub target: Target,
    pub attached: bool,
    exit_due: bool,
    pub exit_error: Option<DeviceError>,
    pub safe_only: bool,
    pub subs: Vec<String>,
    pub last_state: Option<i32>,
}
impl Opened {
    pub fn connect(&mut self) -> Result<(), DeviceError> {
        if let Some(e) = &self.exit_error {
            return Err(e.clone());
        }
        if !self.attached {
            self.api
                .configure("NODE=", &self.target.node)
                .map_err(remote)?;
            self.api
                .configure("PORT=", &self.target.port.to_string())
                .map_err(remote)?;
            self.exit_due = true;
            if let Err(cause) = self
                .api
                .initialize()
                .and_then(|()| self.api.attach(1))
                .map_err(remote)
            {
                let err = match self.disconnect() {
                    Ok(()) => cause,
                    Err(cleanup) => failure(
                        ErrorKind::OutcomeUnknown,
                        format!("initialization: {cause:?}, exit: {cleanup:?}"),
                    ),
                };
                self.exit_error = Some(err.clone());
                return Err(err);
            }
            self.attached = true;
        }
        Ok(())
    }
    pub fn disconnect(&mut self) -> Result<(), DeviceError> {
        if let Some(e) = &self.exit_error {
            return Err(e.clone());
        }
        if self.exit_due {
            self.exit_due = false;
            if let Err(e) = self.api.exit().map_err(remote) {
                self.exit_error = Some(e.clone());
                return Err(e);
            }
        }
        self.attached = false;
        self.last_state = None;
        Ok(())
    }
    fn finish(&mut self) -> Result<(), DeviceError> {
        let close = if self.exit_due {
            self.disconnect()
        } else {
            Ok(())
        };
        let release = self.api.release_tcp().map_err(remote);
        match (close, release) {
            (Err(first), Err(second)) => Err(failure(
                ErrorKind::OutcomeUnknown,
                format!("TRACE32 exit: {first:?}; release: {second:?}"),
            )),
            (Err(e), _) | (_, Err(e)) => Err(e),
            _ => Ok(()),
        }
    }
}
pub struct Backend {
    files: Files,
    driver: DriverDecl,
    device: Option<Opened>,
    next: u64,
    control: Arc<Control>,
    output: Option<OutputSender>,
}
impl Backend {
    pub fn new(files: Files, driver: DriverDecl) -> Result<Self, String> {
        if !matches!(&driver.implements[..],[ty] if ty.name.as_str()=="debugger" && ty.major==1)
            || !matches!(&driver.transports[..],[t] if t.as_str()=="tcp")
            || driver.groups.iter().any(|g| g.as_str() != "symbols")
            || driver.identify.as_deref() != Some("none")
            || !matches!(&driver.open_effects[..],[e] if e.as_str()=="bytes")
        {
            return Err("TRACE32 requires debugger@1, explicit TCP bytes on open, no identity query, and only supported groups".into());
        }
        Ok(Self {
            files,
            driver,
            device: None,
            next: 1,
            control: Arc::default(),
            output: None,
        })
    }
    fn opened(&self, id: &str) -> Result<&Opened, DeviceError> {
        self.device
            .as_ref()
            .filter(|d| d.id == id)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))
    }
}
impl Device for Backend {
    fn declares_safety_timing(&self) -> bool {
        false
    }
    fn control(&self) -> Arc<dyn DeviceControl> {
        self.control.clone()
    }
    fn attach(&mut self, output: OutputSender) {
        self.output = Some(output);
    }
    fn open(
        &mut self,
        req: &device::DeviceOpen,
        end: Instant,
    ) -> Result<device::DeviceOpened, DeviceError> {
        if self.device.is_some() {
            return Err(failure(
                ErrorKind::Rejected,
                "one active TRACE32 channel per adapter process",
            ));
        }
        let safe_only = match req.mode {
            Known::Known(device::OpenMode::Normal) => false,
            Known::Known(device::OpenMode::SafeOnly) => true,
            _ => return Err(unsupported("unknown open mode")),
        };
        let target = crate::target::open(req, &self.driver, &self.files)?;
        let ratings = device::ratings_to_wire(&[])
            .map_err(|e| failure(ErrorKind::Io, format!("ratings: {e:?}")))?;
        let next = self
            .next
            .checked_add(1)
            .ok_or_else(|| failure(ErrorKind::Rejected, "debugger handle exhausted"))?;
        self.control.check(end)?;
        // SAFETY: the admitted pack fixes the digest of this user-selected file;
        // the path remains pinned for the sole serial IO owner. Only system DLL dependencies are searched.
        let mut api = unsafe { RemoteApi::load_trusted(target.dll.path()) }
            .map_err(|e| failure(ErrorKind::Io, format!("TRACE32 DLL: {e:?}")))?;
        api.select_tcp().map_err(remote)?;
        let id = format!("d{}", self.next);
        let mut device = Opened {
            id: id.clone(),
            api,
            target,
            attached: false,
            exit_due: false,
            exit_error: None,
            safe_only,
            subs: Vec::new(),
            last_state: None,
        };
        let started = (|| {
            device.connect()?;
            let state = device.api.state().map_err(remote)?;
            device.last_state = Some(state);
            if let Some(sender) = &self.output {
                sender.try_send(hbs_adapter::DriverOutput::Log(device::Log {
                    level: Known::Known(device::LogLevel::Info),
                    text: format!("TRACE32 T32_GetState = {state}"),
                }))?;
            }
            self.control.check(end)
        })();
        if let Err(cause) = started {
            if let Err(cleanup) = device.finish() {
                return Err(failure(
                    ErrorKind::OutcomeUnknown,
                    format!("TRACE32 open: {cause:?}; close: {cleanup:?}"),
                ));
            }
            return Err(cause);
        }
        self.next = next;
        self.device = Some(device);
        Ok(device::DeviceOpened {
            device: id,
            identity: None,
            endpoints: vec![device::Endpoint {
                id: "ep1".into(),
                type_id: "debugger@1".into(),
                groups: self
                    .driver
                    .groups
                    .iter()
                    .map(|n| n.as_str().to_owned())
                    .collect(),
                channels: vec!["ep1".into()],
                ratings,
            }],
            sent: Vec::new(),
            received: None,
            control_lines: None,
        })
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        self.opened(&call.device).is_ok()
            && endpoint(&call.endpoint, call.channel.as_deref()).is_ok()
            && call.verb == "state"
            && call.args.is_empty()
    }
    fn invoke(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, DeviceError> {
        endpoint(&call.endpoint, call.channel.as_deref())?;
        let d = self
            .device
            .as_mut()
            .filter(|d| d.id == call.device)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        if d.safe_only && call.verb != "state" {
            return Err(failure(
                ErrorKind::Rejected,
                "safe-only debugger connection",
            ));
        }
        *self.control.lock()? = Some((call.call.clone(), false));
        let answer = self.control.check(end).and_then(|()| {
            crate::operations::invoke(
                d,
                call,
                &self.files,
                self.output.as_ref(),
                &self.control,
                end,
            )
        });
        let timely = self.control.check(end);
        self.control.lock()?.take();
        let result = answer?;
        timely?;
        Ok(result)
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        self.opened(&plan.device)?;
        plan.plan.iter().try_for_each(validate_item)
    }
    fn safe_item(
        &mut self,
        id: &str,
        item: &device::SafePlanEntry,
        end: Instant,
    ) -> SafeItemOutcome {
        let mut issued = false;
        let result = (|| {
            validate_item(item)?;
            self.control.check(end)?;
            let d = self
                .device
                .as_mut()
                .filter(|d| d.id == id)
                .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
            if let Some(e) = &d.exit_error {
                return Err(e.clone());
            }
            if item.target == "disconnect" {
                issued = d.exit_due;
                d.disconnect()?;
            } else {
                if !d.attached {
                    return Err(failure(ErrorKind::Rejected, "debugger is disconnected"));
                }
                issued = true;
                d.api.halt().map_err(remote)?;
            }
            Ok(())
        })();
        match result {
            Ok(()) if issued => SafeItemOutcome::Commanded,
            result => {
                let e = result.err().unwrap_or_else(|| {
                    failure(
                        ErrorKind::NotSent,
                        "already disconnected; no vendor command issued",
                    )
                });
                let reason = device::SafeReason {
                    kind: Known::Known(if issued {
                        device::SafeReasonKind::Io
                    } else {
                        device::SafeReasonKind::Rejected
                    }),
                    detail: Some(format!("TRACE32: {e:?}")),
                };
                if issued {
                    SafeItemOutcome::CommandedWithReason(reason)
                } else {
                    SafeItemOutcome::NotCommanded(reason)
                }
            }
        }
    }
    fn subscribe(
        &mut self,
        req: &device::Subscribe,
        id: &str,
        _: Instant,
    ) -> Result<(), DeviceError> {
        endpoint(&req.endpoint, req.channel.as_deref())?;
        let d = self
            .device
            .as_mut()
            .filter(|d| d.id == req.device)
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        if req.stream != "halted" || d.safe_only || d.subs.len() >= hbs_adapter::MAX_STREAMS {
            return Err(unsupported("unavailable debugger stream"));
        }
        d.subs.push(id.into());
        Ok(())
    }
    fn close(&mut self, id: &str) -> Result<(), DeviceError> {
        self.opened(id)?;
        let mut device = self
            .device
            .take()
            .ok_or_else(|| failure(ErrorKind::Rejected, "unknown debugger handle"))?;
        device.finish()
    }
}
