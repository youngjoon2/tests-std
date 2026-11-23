use hbs_adapter::{
    AdapterIdentity, CallOutput, Device, DeviceControl, DeviceError, DriverOutput, OutputSender,
    ReturnedValue, SafeItemOutcome, StreamSample,
};
use hbs_schema::Origin;
use hbs_wire::{
    Known, RawJson,
    device::{self, ErrorKind},
};
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Component, PathBuf},
    sync::{Arc, Condvar, Mutex},
    time::Instant,
};

fn error(detail: impl Into<String>) -> DeviceError {
    DeviceError {
        kind: ErrorKind::Io,
        detail: Some(detail.into()),
        received: None,
    }
}
fn raw(text: &str) -> Result<RawJson, DeviceError> {
    hbs_rpc::RawValue::from_string(text.into())
        .map(RawJson::new)
        .map_err(|fault| error(fault.to_string()))
}
struct Journal(Mutex<File>);
impl Journal {
    fn line(&self, text: &str) -> Result<(), DeviceError> {
        let mut file = self.0.lock().map_err(|_| error("journal lock poisoned"))?;
        writeln!(file, "{text}")
            .and_then(|()| file.flush())
            .map_err(|fault| error(format!("journal: {fault}")))
    }
}
#[derive(Default)]
struct State {
    cancelled: Option<String>,
    bytes: Option<Vec<u8>>,
}
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    journal: Arc<Journal>,
}
impl DeviceControl for Shared {
    fn cancel(&self, call: &str) -> Result<(), DeviceError> {
        self.journal.line(&format!("cancel {call}"))?;
        self.state
            .lock()
            .map_err(|_| error("control lock poisoned"))?
            .cancelled = Some(call.into());
        self.changed.notify_all();
        Ok(())
    }
    fn kick(&self, device: &str, _deadline: Instant) -> Result<(), DeviceError> {
        self.journal.line(&format!("kick {device}"))?;
        Err(DeviceError {
            kind: ErrorKind::Unsupported,
            detail: Some("rig declares no watchdog".into()),
            received: None,
        })
    }
    fn health(&self, device: &str, _deadline: Instant) -> Result<device::HealthDone, DeviceError> {
        self.journal.line(&format!("health {device}"))?;
        Err(DeviceError {
            kind: ErrorKind::Unsupported,
            detail: Some("rig has no independent health reading".into()),
            received: None,
        })
    }
    fn tunnel_read(
        &self,
        input: &device::TunnelRead,
        _deadline: Instant,
    ) -> Result<(), DeviceError> {
        self.journal.line(&format!(
            "tunnel-read {} {}",
            input.tunnel.as_str(),
            input.bytes.len()
        ))?;
        self.state
            .lock()
            .map_err(|_| error("control lock poisoned"))?
            .bytes = Some(input.bytes.clone());
        self.changed.notify_all();
        Ok(())
    }
}
struct Rig {
    case: String,
    owner_exit_barrier: Option<File>,
    shared: Arc<Shared>,
    output: Option<OutputSender>,
}
impl Rig {
    fn output(&self, output: DriverOutput) -> Result<(), DeviceError> {
        self.output
            .as_ref()
            .ok_or_else(|| error("runtime did not attach output"))?
            .try_send(output)
    }
    fn sample(&self, subscription: &str, text: &str) -> Result<(), DeviceError> {
        let arrived = hbs_adapter::stamp().map_err(|fault| error(format!("{fault:?}")))?;
        self.output(DriverOutput::Sample(StreamSample {
            subscription: subscription.into(),
            earliest: None,
            arrived,
            origin: Origin::Measured,
            data: vec![(
                "text".into(),
                device::DataValue {
                    value: raw(text)?,
                    unit: None,
                    kind: Some(Known::Known(device::ValueKind::Text)),
                },
            )],
        }))
    }
}
impl Device for Rig {
    fn discover(
        &self,
        query: &device::DiscoveryQuery,
        _: Instant,
    ) -> Result<device::DiscoveryResult, DeviceError> {
        self.shared
            .journal
            .line(&format!("discover {} {}", query.driver, query.transport))?;
        let candidates = if query.driver == "example.bridge" && query.transport == "hid" {
            vec![device::DiscoveryCandidate {
                address: "hid:location=EXAMPLE-PORT".into(),
                hint: device::DiscoveryHint {
                    location: Some("EXAMPLE-PORT".into()),
                    ..Default::default()
                },
            }]
        } else {
            vec![]
        };
        Ok(device::DiscoveryResult {
            candidates,
            issues: Vec::new(),
        })
    }
    fn control(&self) -> Arc<dyn DeviceControl> {
        self.shared.clone()
    }
    fn attach(&mut self, output: OutputSender) {
        self.output = Some(output);
    }
    fn open(
        &mut self,
        request: &device::DeviceOpen,
        _deadline: Instant,
    ) -> Result<device::DeviceOpened, DeviceError> {
        let mode = match &request.mode {
            Known::Known(mode) => mode.as_str(),
            Known::Unrecognized(text) => text,
        };
        self.shared
            .journal
            .line(&format!("open {} {mode}", request.instance))?;
        Ok(device::DeviceOpened {
            device: request.instance.clone(),
            identity: None,
            endpoints: vec![device::Endpoint {
                id: "supply".into(),
                type_id: "supply@1".into(),
                groups: Vec::new(),
                channels: vec!["a".into(), "b".into()],
                ratings: raw("{}")?,
            }],
            sent: Vec::new(),
            received: None,
            control_lines: None,
        })
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        call.verb == "state"
    }
    fn invoke(
        &mut self,
        call: &device::Invoke,
        _deadline: Instant,
    ) -> Result<CallOutput, DeviceError> {
        self.shared.journal.line(&format!(
            "invoke {} {} {}",
            call.device, call.call, call.verb
        ))?;
        self.output(DriverOutput::Log(device::Log {
            level: Known::Known(device::LogLevel::Info),
            text: format!("invoke-entered {}", call.call),
        }))?;
        if call.verb == "raw_error" {
            return Err(DeviceError {
                kind: ErrorKind::Io,
                detail: Some("unparsed reply".into()),
                received: Some(vec![0, 255, 13, 10]),
            });
        }
        if self.case == "blocked" || self.case == "grace" {
            let mut state = self
                .shared
                .state
                .lock()
                .map_err(|_| error("device lock poisoned"))?;
            if call.verb == "tunnel" {
                let tunnel = device::TunnelAddress::parse("tunnel:EXAMPLE")
                    .ok_or_else(|| error("rig tunnel literal"))?;
                self.output(DriverOutput::Tunnel(device::TunnelWrite {
                    tunnel,
                    bytes: vec![0, 255, 13, 10],
                }))?;
            }
            while if call.verb == "uncancellable" {
                true
            } else if call.verb == "tunnel" {
                state.bytes.is_none()
            } else {
                state.cancelled.as_deref() != Some(call.call.as_str())
            } {
                state = self
                    .shared
                    .changed
                    .wait(state)
                    .map_err(|_| error("device wait poisoned"))?;
            }
            state.cancelled = None;
            self.shared
                .journal
                .line(&format!("released {}", call.call))?;
        }
        Ok(CallOutput {
            outcome: device::Outcome::Done,
            values: vec![ReturnedValue {
                name: "output".into(),
                value: device::ArgValue {
                    value: raw("false")?,
                    unit: None,
                    kind: Some(Known::Known(device::ValueKind::Bool)),
                },
                origin: Origin::Commanded,
            }],
        })
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        if plan
            .plan
            .iter()
            .any(|item| !matches!(item.target.as_str(), "off" | "fail"))
        {
            return Err(DeviceError {
                kind: ErrorKind::Rejected,
                detail: Some("rig safety declarations are off and fail".into()),
                received: None,
            });
        }
        Ok(())
    }
    fn safe_item(
        &mut self,
        device: &str,
        item: &device::SafePlanEntry,
        _deadline: Instant,
    ) -> SafeItemOutcome {
        if let Some(barrier) = self.owner_exit_barrier.take()
            && let Err(failure) = barrier.lock_shared()
        {
            return SafeItemOutcome::NotCommanded(device::SafeReason {
                kind: Known::Known(device::SafeReasonKind::Io),
                detail: Some(format!("owner exit barrier: {failure}")),
            });
        }
        if let Err(error) = self
            .shared
            .journal
            .line(&format!("safe {device} {} {}", item.channel, item.target))
        {
            return SafeItemOutcome::NotCommanded(device::SafeReason {
                kind: Known::Known(device::SafeReasonKind::Io),
                detail: error.detail,
            });
        }
        if self.case == "safe-failure" && item.target == "fail" {
            SafeItemOutcome::NotCommanded(device::SafeReason {
                kind: Known::Known(device::SafeReasonKind::DeviceRejected),
                detail: Some("hand refusal\r\nEXAMPLE".into()),
            })
        } else {
            SafeItemOutcome::Commanded
        }
    }
    fn subscribe(
        &mut self,
        request: &device::Subscribe,
        subscription: &str,
        _deadline: Instant,
    ) -> Result<(), DeviceError> {
        self.shared
            .journal
            .line(&format!("subscribe {} {subscription}", request.device))?;
        if self.case == "overflow" {
            for _ in 0..=hbs_adapter::DRIVER_OUTPUT_SLOTS {
                self.sample(subscription, "\"one\"")?;
            }
            return Ok(());
        }
        if self.case != "stream" {
            return Err(DeviceError {
                kind: ErrorKind::Unsupported,
                detail: Some("rig case has no stream".into()),
                received: None,
            });
        }
        for text in ["\"one\"", "\"two\"", "\"three\""] {
            self.sample(subscription, text)?;
        }
        Ok(())
    }
    fn close(&mut self, device: &str) -> Result<(), DeviceError> {
        self.shared.journal.line(&format!("close {device}"))
    }
}

pub(super) fn run() -> Result<i32, String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let after_owner = args.len() == 5 && args[4] == "--after-owner-exit";
    if (args.len() != 4 && !after_owner) || args[0] != "--case" || args[2] != "--journal" {
        return Err("usage: --case <idle|blocked|grace|safe-failure|stream|overflow> --journal <absolute new file under target>".into());
    }
    let case = args[1].to_str().ok_or("case is not UTF-8")?.to_owned();
    if !matches!(
        case.as_str(),
        "idle" | "blocked" | "grace" | "safe-failure" | "stream" | "overflow"
    ) {
        return Err("unknown rig case".into());
    }
    let path = PathBuf::from(&args[3]);
    if !path.is_absolute() {
        return Err("journal must be absolute".into());
    }
    let parent = path
        .parent()
        .ok_or("journal has no parent")?
        .canonicalize()
        .map_err(|error| format!("journal parent: {error}"))?;
    if !parent
        .components()
        .any(|part| matches!(part, Component::Normal(name) if name == "target"))
    {
        return Err("journal must be in target scratch".into());
    }
    let owner_exit_barrier = if after_owner {
        Some(
            File::open(parent.join("owner-exit.barrier"))
                .map_err(|e| format!("owner exit barrier: {e}"))?,
        )
    } else {
        None
    };
    let name = path.file_name().ok_or("journal has no file name")?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(parent.join(name))
        .map_err(|error| format!("new journal: {error}"))?;
    let journal = Arc::new(Journal(Mutex::new(file)));
    journal
        .line("hbs-adapter-journal 1")
        .map_err(|error| format!("{error:?}"))?;
    let shared = Arc::new(Shared {
        state: Mutex::new(State::default()),
        changed: Condvar::new(),
        journal: journal.clone(),
    });
    let identity = AdapterIdentity {
        peer: device::PeerInfo {
            name: "EXAMPLE_ADAPTER".into(),
            version: "1".into(),
        },
        manifest_digest: "a".repeat(64),
    };
    let exit = hbs_adapter::serve(
        Rig {
            case,
            owner_exit_barrier,
            shared,
            output: None,
        },
        identity,
        hbs_adapter::PRODUCT_LIMITS,
    )
    .map_err(|error| format!("runtime: {error:?}"))?;
    if exit != hbs_adapter::AdapterExit::Deadline {
        journal
            .line(&format!("end {}", exit.code()))
            .map_err(|error| format!("{error:?}"))?;
    }
    Ok(exit.code())
}
