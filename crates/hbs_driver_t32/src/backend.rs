use crate::fault::{Fault, api_korean, failure, kept_debug, unsupported, wire_text};
use crate::target::Target;
use hbs_adapter::{
    CallOutput, Device, DeviceControl, DeviceError, OutputSender, SafeItemOutcome,
    debugger::{endpoint, validate_item},
};
use hbs_bench::DriverDecl;
use hbs_files::executable_pack::Files;
use hbs_schema::{
    human_text,
    language::{Language, LocalizedText},
};
use hbs_transport::t32::{ApiError, RemoteApi};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

/// A failed Remote API use. Its English keeps the `Debug` form `TRACE32 Remote API: {e:?}`
/// that records and tests compare; its Korean names the failure in words.
pub fn remote(e: ApiError) -> Fault {
    failure(
        ErrorKind::OutcomeUnknown,
        kept_debug(
            format!("TRACE32 Remote API: {e:?}"),
            format!("TRACE32 Remote API: {}", api_korean(&e)),
        ),
    )
}
pub fn unknown_handle() -> Fault {
    failure(
        ErrorKind::Rejected,
        human_text!("unknown debugger handle", "모르는 디버거 핸들"),
    )
}
fn cancellation_poisoned() -> Fault {
    failure(
        ErrorKind::Io,
        human_text!(
            "debugger cancellation state poisoned",
            "디버거 취소 상태 잠금이 깨짐"
        ),
    )
}
/// A failure that holds two others, a failed step and its failed cleanup: `words` puts their
/// texts (in English the `Debug` forms of their wire errors, as they always were) in place.
fn composed(
    words: impl Fn(Language, &str, &str) -> String,
    first: &Fault,
    second: &Fault,
) -> Fault {
    let (first, second) = (first.described(), second.described());
    failure(
        ErrorKind::OutcomeUnknown,
        kept_debug(
            words(Language::English, &first.english, &second.english),
            words(Language::Korean, &first.korean, &second.korean),
        ),
    )
}
/// A log line of this driver: the English half goes on the wire.
pub fn log(level: device::LogLevel, text: LocalizedText) -> device::Log {
    device::Log {
        level: Known::Known(level),
        text: wire_text(text),
    }
}
#[derive(Default)]
pub struct Control {
    active: Mutex<Option<(String, bool)>>,
    changed: Condvar,
}
impl Control {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Option<(String, bool)>>, Fault> {
        self.active.lock().map_err(|_| cancellation_poisoned())
    }
    pub fn check(&self, end: Instant) -> Result<(), Fault> {
        if Instant::now() >= end
            || self
                .lock()?
                .as_ref()
                .is_some_and(|(_, cancelled)| *cancelled)
        {
            return Err(failure(
                ErrorKind::OutcomeUnknown,
                human_text!(
                    "debugger operation cancelled or deadline elapsed",
                    "디버거 작업이 취소되었거나 기한이 지남"
                ),
            ));
        }
        Ok(())
    }
    pub fn next_sample(&self, end: Instant) -> Result<(), Fault> {
        let guard = self.lock()?;
        let budget = end
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(100));
        let (guard, _) = self
            .changed
            .wait_timeout_while(guard, budget, |active| {
                active.as_ref().is_some_and(|(_, cancelled)| !*cancelled)
            })
            .map_err(|_| cancellation_poisoned())?;
        drop(guard);
        self.check(end)
    }
    fn cancel_call(&self, id: &str) -> Result<(), Fault> {
        if let Some((active, cancelled)) = self.lock()?.as_mut()
            && active == id
        {
            *cancelled = true;
            self.changed.notify_all();
        }
        Ok(())
    }
}
impl DeviceControl for Control {
    fn cancel(&self, id: &str) -> Result<(), DeviceError> {
        self.cancel_call(id).map_err(Fault::wire)
    }
    fn kick(&self, _: &str, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported(human_text!(
            "no independent debugger watchdog",
            "독립된 디버거 워치독 없음"
        ))
        .wire())
    }
    fn health(&self, _: &str, _: Instant) -> Result<device::HealthDone, DeviceError> {
        Err(unsupported(human_text!(
            "no independent debugger health reply",
            "독립된 디버거 건강 점검 응답 없음"
        ))
        .wire())
    }
    fn tunnel_read(&self, _: &device::TunnelRead, _: Instant) -> Result<(), DeviceError> {
        Err(unsupported(human_text!(
            "TRACE32 uses its selected TCP channel",
            "TRACE32 드라이버는 고른 TCP 채널을 쓴다"
        ))
        .wire())
    }
}

pub struct Opened {
    pub id: String,
    pub api: RemoteApi,
    pub target: Target,
    pub attached: bool,
    exit_due: bool,
    pub exit_error: Option<Fault>,
    pub safe_only: bool,
    pub subs: Vec<String>,
    pub last_state: Option<i32>,
}
impl Opened {
    pub fn connect(&mut self) -> Result<(), Fault> {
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
                    Err(cleanup) => composed(
                        |language, cause, exit| {
                            hbs_schema::human_format!(
                                language,
                                "initialization: {cause}, exit: {exit}",
                                "초기화: {cause}, 종료: {exit}"
                            )
                        },
                        &cause,
                        &cleanup,
                    ),
                };
                self.exit_error = Some(err.clone());
                return Err(err);
            }
            self.attached = true;
        }
        Ok(())
    }
    pub fn disconnect(&mut self) -> Result<(), Fault> {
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
    fn finish(&mut self) -> Result<(), Fault> {
        let close = if self.exit_due {
            self.disconnect()
        } else {
            Ok(())
        };
        let release = self.api.release_tcp().map_err(remote);
        match (close, release) {
            (Err(first), Err(second)) => Err(composed(
                |language, exit, release| {
                    hbs_schema::human_format!(
                        language,
                        "TRACE32 exit: {exit}; release: {release}",
                        "TRACE32 종료: {exit}; 해제: {release}"
                    )
                },
                &first,
                &second,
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
    pub fn new(files: Files, driver: DriverDecl) -> Result<Self, LocalizedText> {
        if !matches!(&driver.implements[..],[ty] if ty.name.as_str()=="debugger" && ty.major==1)
            || !matches!(&driver.transports[..],[t] if t.as_str()=="tcp")
            || driver.groups.iter().any(|g| g.as_str() != "symbols")
            || driver.identify.as_deref() != Some("none")
            || !matches!(&driver.open_effects[..],[e] if e.as_str()=="bytes")
        {
            return Err(human_text!(
                "TRACE32 requires debugger@1, explicit TCP bytes on open, no identity query, and only supported groups",
                "TRACE32 드라이버에는 `debugger@1`, 열 때 명시한 TCP 바이트, 신원 질의 없음, 지원하는 그룹만이 필요하다"
            ));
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
    fn opened(&self, id: &str) -> Result<&Opened, Fault> {
        self.device
            .as_ref()
            .filter(|d| d.id == id)
            .ok_or_else(unknown_handle)
    }
    fn open_device(
        &mut self,
        req: &device::DeviceOpen,
        end: Instant,
    ) -> Result<device::DeviceOpened, Fault> {
        if self.device.is_some() {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!(
                    "one active TRACE32 channel per adapter process",
                    "어댑터 프로세스마다 활성 TRACE32 채널은 하나"
                ),
            ));
        }
        let safe_only = match req.mode {
            Known::Known(device::OpenMode::Normal) => false,
            Known::Known(device::OpenMode::SafeOnly) => true,
            _ => {
                return Err(unsupported(human_text!(
                    "unknown open mode",
                    "모르는 열기 모드"
                )));
            }
        };
        let target = crate::target::open(req, &self.driver, &self.files)?;
        let ratings = device::ratings_to_wire(&[]).map_err(|e| {
            failure(
                ErrorKind::Io,
                kept_debug(
                    format!("ratings: {e:?}"),
                    format!("정격을 쓰지 못함: {}", e.message_in(Language::Korean)),
                ),
            )
        })?;
        let next = self.next.checked_add(1).ok_or_else(|| {
            failure(
                ErrorKind::Rejected,
                human_text!("debugger handle exhausted", "디버거 핸들 번호가 다 떨어짐"),
            )
        })?;
        self.control.check(end)?;
        // SAFETY: the admitted pack fixes the digest of this user-selected file;
        // the path remains pinned for the sole serial IO owner. Only system DLL dependencies are searched.
        let mut api = unsafe { RemoteApi::load_trusted(target.dll.path()) }.map_err(|e| {
            failure(
                ErrorKind::Io,
                kept_debug(
                    format!("TRACE32 DLL: {e:?}"),
                    format!("TRACE32 DLL: {}", api_korean(&e)),
                ),
            )
        })?;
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
        let started = (|| -> Result<(), Fault> {
            device.connect()?;
            let state = device.api.state().map_err(remote)?;
            device.last_state = Some(state);
            if let Some(sender) = &self.output {
                sender.try_send(hbs_adapter::DriverOutput::Log(log(
                    device::LogLevel::Info,
                    human_text!(
                        "TRACE32 T32_GetState = {state}",
                        "TRACE32 T32_GetState = {state}"
                    ),
                )))?;
            }
            self.control.check(end)
        })();
        if let Err(cause) = started {
            if let Err(cleanup) = device.finish() {
                return Err(composed(
                    |language, open, close| {
                        hbs_schema::human_format!(
                            language,
                            "TRACE32 open: {open}; close: {close}",
                            "TRACE32 열기: {open}; 닫기: {close}"
                        )
                    },
                    &cause,
                    &cleanup,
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
    fn call(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, Fault> {
        endpoint(&call.endpoint, call.channel.as_deref())?;
        let d = self
            .device
            .as_mut()
            .filter(|d| d.id == call.device)
            .ok_or_else(unknown_handle)?;
        if d.safe_only && call.verb != "state" {
            return Err(failure(
                ErrorKind::Rejected,
                human_text!("safe-only debugger connection", "안전 전용 디버거 연결"),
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
    fn subscribe_stream(&mut self, req: &device::Subscribe, id: &str) -> Result<(), Fault> {
        endpoint(&req.endpoint, req.channel.as_deref())?;
        let d = self
            .device
            .as_mut()
            .filter(|d| d.id == req.device)
            .ok_or_else(unknown_handle)?;
        if req.stream != "halted" || d.safe_only || d.subs.len() >= hbs_adapter::MAX_STREAMS {
            return Err(unsupported(human_text!(
                "unavailable debugger stream",
                "쓸 수 없는 디버거 스트림"
            )));
        }
        d.subs.push(id.into());
        Ok(())
    }
    fn close_device(&mut self, id: &str) -> Result<(), Fault> {
        self.opened(id)?;
        let mut device = self.device.take().ok_or_else(unknown_handle)?;
        device.finish()
    }
}
/// The reason of a failed safety item. Its detail keeps the English `TRACE32: {e:?}` of the
/// wire error.
fn safe_reason(issued: bool, error: &Fault) -> device::SafeReason {
    let described = error.described();
    device::SafeReason {
        kind: Known::Known(if issued {
            device::SafeReasonKind::Io
        } else {
            device::SafeReasonKind::Rejected
        }),
        detail: Some(wire_text(kept_debug(
            format!("TRACE32: {}", described.english),
            format!("TRACE32: {}", described.korean),
        ))),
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
        self.open_device(req, end).map_err(Fault::wire)
    }
    fn declares_safe_read(&self, call: &device::Invoke) -> bool {
        self.opened(&call.device).is_ok()
            && endpoint(&call.endpoint, call.channel.as_deref()).is_ok()
            && call.verb == "state"
            && call.args.is_empty()
    }
    fn invoke(&mut self, call: &device::Invoke, end: Instant) -> Result<CallOutput, DeviceError> {
        self.call(call, end).map_err(Fault::wire)
    }
    fn validate_safe_plan(&self, plan: &device::SafePlan) -> Result<(), DeviceError> {
        self.opened(&plan.device).map_err(Fault::wire)?;
        plan.plan.iter().try_for_each(validate_item)
    }
    fn safe_item(
        &mut self,
        id: &str,
        item: &device::SafePlanEntry,
        end: Instant,
    ) -> SafeItemOutcome {
        let mut issued = false;
        let result = (|| -> Result<(), Fault> {
            validate_item(item)?;
            self.control.check(end)?;
            let d = self
                .device
                .as_mut()
                .filter(|d| d.id == id)
                .ok_or_else(unknown_handle)?;
            if let Some(e) = &d.exit_error {
                return Err(e.clone());
            }
            if item.target == "disconnect" {
                issued = d.exit_due;
                d.disconnect()?;
            } else {
                if !d.attached {
                    return Err(failure(
                        ErrorKind::Rejected,
                        human_text!("debugger is disconnected", "디버거 연결이 끊김"),
                    ));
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
                        human_text!(
                            "already disconnected; no vendor command issued",
                            "이미 연결이 끊김 · 벤더 명령을 보내지 않음"
                        ),
                    )
                });
                let reason = safe_reason(issued, &e);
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
        self.subscribe_stream(req, id).map_err(Fault::wire)
    }
    fn close(&mut self, id: &str) -> Result<(), DeviceError> {
        self.close_device(id).map_err(Fault::wire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A backend of the hand TRACE32 pack (`fixtures/s5/debugger/native-t32`) in a scratch
    /// folder, with no device open. Its vendor DLL digest is a well-formed example; no DLL is
    /// loaded by any case here.
    fn backend(prefix: &str) -> (Backend, std::path::PathBuf) {
        let scratch = hbs_testkit::scratch_dir(prefix);
        let digest = format!("sha256:{}", "0".repeat(64));
        std::fs::write(
            scratch.join("pack.toml"),
            include_str!("../../../fixtures/s5/debugger/native-t32/pack.toml")
                .replace("@LIBRARY_DIGEST@", &digest),
        )
        .unwrap();
        std::fs::write(
            scratch.join("target.toml"),
            include_bytes!("../../../fixtures/s5/debugger/native-t32/target.toml"),
        )
        .unwrap();
        // Listed by the pack, never run: the backend under test runs in this process.
        std::fs::write(scratch.join("debugger.exe"), b"EXAMPLE").unwrap();
        let files = Files::read(&scratch).unwrap();
        let decl = files.manifest.drivers[0].clone();
        (Backend::new(files, decl).unwrap(), scratch)
    }
    fn open_of(driver: &str, address: &str, mode: Known<device::OpenMode>) -> device::DeviceOpen {
        device::DeviceOpen {
            instance: "EXAMPLE0001".into(),
            driver: driver.into(),
            address: address.into(),
            unit: None,
            settings: device::settings_to_wire(&[]).unwrap(),
            target: None,
            mode,
            deadline_ms: 400,
        }
    }
    /// The words of a failure this driver made, checked: its Korean half has no English prose.
    fn paired(fault: &Fault) -> &LocalizedText {
        let Fault::Driver { text, .. } = fault else {
            panic!("a failure of another crate where this driver words it: {fault:?}");
        };
        assert_eq!(
            crate::fault::english_prose(&text.korean),
            None,
            "English prose in the Korean of {:?}",
            text.english
        );
        text
    }

    /// UXR-L1 (`ux.md` 13.1): the failures of the backend's real paths before any vendor DLL
    /// is loaded (refused opens, an undeclared DLL digest, calls, subscriptions and closes of
    /// an unknown handle, an elapsed deadline, the control's refusals) carry a Korean text
    /// without English prose, and the English half that goes on the wire as `detail` keeps
    /// the bytes it had. Catches a Korean template reverted to the English sentence (or
    /// English prose written into it), a changed English text, and a boundary that sends the
    /// Korean half or drops the detail.
    #[test]
    fn the_backend_failures_are_paired_and_send_their_english_unchanged() {
        let end = Instant::now() + Duration::from_secs(3);
        let (mut backend, scratch) = backend("trace32-words");
        let mut wrong = backend.driver.clone();
        wrong.open_effects.clear();
        let refusal = Backend::new(Files::read(&scratch).unwrap(), wrong)
            .err()
            .unwrap();
        assert_eq!(crate::fault::english_prose(&refusal.korean), None);
        assert_eq!(
            wire_text(refusal),
            "TRACE32 requires debugger@1, explicit TCP bytes on open, no identity query, and only supported groups"
        );
        let mut undigested = backend.driver.clone();
        for setting in &mut undigested.settings {
            if setting.name.as_str() == "api_sha256" {
                setting.default = None;
            }
        }
        let normal = || Known::Known(device::OpenMode::Normal);
        let unknown = || device::Invoke {
            device: "d9".into(),
            endpoint: "ep1".into(),
            call: "c1".into(),
            verb: "state".into(),
            channel: Some("ep1".into()),
            args: Vec::new(),
            deadline_ms: 400,
            artifact_dir: None,
        };
        let cases: Vec<(Fault, &str)> = vec![
            (
                backend
                    .open_device(
                        &open_of(
                            "example.t32",
                            "tcp:192.0.2.1:20000",
                            Known::Unrecognized("EXAMPLE".into()),
                        ),
                        end,
                    )
                    .unwrap_err(),
                "unknown open mode",
            ),
            (
                backend
                    .open_device(
                        &open_of("example.other", "tcp:192.0.2.1:20000", normal()),
                        end,
                    )
                    .unwrap_err(),
                "wrong debugger driver or unit",
            ),
            (
                backend
                    .open_device(&open_of("example.t32", "serial:COM1", normal()), end)
                    .unwrap_err(),
                "TRACE32 requires an explicit TCP address",
            ),
            (
                backend
                    .open_device(
                        &open_of("example.t32", "tcp:localhost:20000", normal()),
                        end,
                    )
                    .unwrap_err(),
                "TCP address: HostName",
            ),
            (
                crate::target::open(
                    &open_of("example.t32", "tcp:192.0.2.1:20000", normal()),
                    &undigested,
                    &backend.files,
                )
                .err()
                .unwrap(),
                "admitted pack does not declare the vendor DLL digest",
            ),
            (
                backend.call(&unknown(), end).unwrap_err(),
                "unknown debugger handle",
            ),
            (
                backend
                    .subscribe_stream(
                        &device::Subscribe {
                            device: "d9".into(),
                            endpoint: "ep1".into(),
                            stream: "halted".into(),
                            channel: None,
                            credit: 1,
                        },
                        "s1",
                    )
                    .unwrap_err(),
                "unknown debugger handle",
            ),
            (
                backend.close_device("d9").unwrap_err(),
                "unknown debugger handle",
            ),
            (
                backend.control.check(Instant::now()).unwrap_err(),
                "debugger operation cancelled or deadline elapsed",
            ),
        ];
        for (fault, english) in cases {
            assert_eq!(paired(&fault).english, english);
            assert_eq!(fault.clone().wire().detail.as_deref(), Some(english));
        }
        let tunnel = device::TunnelRead {
            tunnel: device::TunnelAddress::parse("tunnel:conformance").unwrap(),
            bytes: Vec::new(),
        };
        for (refused, english) in [
            (
                backend.control.kick("d1", end).unwrap_err(),
                "no independent debugger watchdog",
            ),
            (
                backend.control.health("d1", end).map(|_| ()).unwrap_err(),
                "no independent debugger health reply",
            ),
            (
                backend.control.tunnel_read(&tunnel, end).unwrap_err(),
                "TRACE32 uses its selected TCP channel",
            ),
        ] {
            assert_eq!(refused.detail.as_deref(), Some(english));
        }
        drop(backend);
        std::fs::remove_dir_all(scratch).unwrap();
    }

    /// UXR-L1: every failed Remote API use keeps its English `TRACE32 Remote API: {e:?}` and
    /// is worded in Korean. Catches a variant whose Korean is its `Debug` name or English
    /// prose, and a changed English.
    #[test]
    fn each_remote_api_failure_is_worded_in_korean() {
        for (error, english) in [
            (ApiError::RelativePath, "TRACE32 Remote API: RelativePath"),
            (ApiError::EmbeddedNul, "TRACE32 Remote API: EmbeddedNul"),
            (
                ApiError::Load(-2147024770),
                "TRACE32 Remote API: Load(-2147024770)",
            ),
            (
                ApiError::Missing("T32_Init"),
                "TRACE32 Remote API: Missing(\"T32_Init\")",
            ),
            (ApiError::Status(-1), "TRACE32 Remote API: Status(-1)"),
            (ApiError::InvalidWidth, "TRACE32 Remote API: InvalidWidth"),
            (ApiError::Channel, "TRACE32 Remote API: Channel"),
        ] {
            let fault = remote(error);
            assert_eq!(paired(&fault).english, english);
        }
    }

    /// UXR-L1: the reason of a failed safety item and a failure composed of a failed step and
    /// its failed cleanup keep the English they always had (the `Debug` forms of the wire
    /// errors) and say the same in Korean words, also for a refusal `hbs_adapter` worded
    /// (whose words stand after the raw marker). Catches a changed English, a Korean that is
    /// the `Debug` form or English prose, and a composition that drops one of its two causes.
    #[test]
    fn safety_reasons_and_composed_failures_keep_their_english_and_are_worded_in_korean() {
        let end = Instant::now() + Duration::from_secs(3);
        let (mut backend, scratch) = backend("trace32-reason");
        let item = |target: &str| device::SafePlanEntry {
            endpoint: "ep1".into(),
            channel: "ep1".into(),
            target: target.into(),
            delay_ms: 0,
            grace_ms: 0,
            session_id: None,
        };
        let SafeItemOutcome::NotCommanded(reason) = backend.safe_item("d9", &item("halt"), end)
        else {
            panic!("an unknown handle commands nothing");
        };
        assert_eq!(
            reason.detail.as_deref(),
            Some(
                "TRACE32: DeviceError { kind: Rejected, detail: Some(\"unknown debugger handle\"), received: None }"
            )
        );
        let adapter = Fault::from(validate_item(&item("EXAMPLE")).unwrap_err());
        for fault in [unknown_handle(), remote(ApiError::Status(-1)), adapter] {
            let described = fault.described();
            assert_eq!(described.english, format!("{:?}", fault.clone().wire()));
            assert_eq!(
                crate::fault::english_prose(&described.korean),
                None,
                "{}",
                described.english
            );
            assert!(
                !described.korean.contains("DeviceError"),
                "{}",
                described.korean
            );
        }
        let (cause, cleanup) = (remote(ApiError::Status(-1)), remote(ApiError::Channel));
        let both = composed(
            |language, cause, exit| {
                hbs_schema::human_format!(
                    language,
                    "initialization: {cause}, exit: {exit}",
                    "초기화: {cause}, 종료: {exit}"
                )
            },
            &cause,
            &cleanup,
        );
        assert_eq!(
            paired(&both).english,
            format!(
                "initialization: {:?}, exit: {:?}",
                cause.clone().wire(),
                cleanup.clone().wire()
            )
        );
        let korean = &paired(&both).korean;
        assert!(korean.contains(&cause.described().korean), "{korean}");
        assert!(korean.contains(&cleanup.described().korean), "{korean}");
        drop(backend);
        std::fs::remove_dir_all(scratch).unwrap();
    }
}
