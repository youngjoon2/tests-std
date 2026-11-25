//! Native notifications only. Tests inject the same ConsoleSignal mapping without generating
//! desktop input, shutdown, logoff, suspend or a console event.
use crate::{
    CliError, ConsoleSignal,
    run_bridge::{RunBridge, Signal},
};
use std::sync::{Arc, Mutex, Weak};

static LISTENER: Mutex<Option<Weak<RunBridge>>> = Mutex::new(None);

fn deliver(signal: ConsoleSignal) {
    let bridge = LISTENER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .and_then(Weak::upgrade);
    if let Some(bridge) = bridge {
        bridge.signal(Signal::Console(signal));
        if matches!(
            signal,
            ConsoleSignal::Close | ConsoleSignal::Logoff | ConsoleSignal::Shutdown
        ) {
            // The OS may grant less time; this is an upper bound, never a guarantee of safety.
            bridge.wait_complete(std::time::Duration::from_secs(5));
        }
    }
}

pub(crate) trait PowerPort {
    fn prevent_sleep(&mut self, armed: bool) -> Result<(), String>;
}

#[derive(Default)]
pub(crate) struct Power<P> {
    port: P,
    armed: bool,
}

impl<P: PowerPort> Power<P> {
    pub(crate) fn recorded(&mut self, body: &hbs_record::EventBody) -> Result<(), CliError> {
        if let hbs_record::EventBody::Arm(arm) = body {
            match arm.state {
                hbs_record::ArmState::Armed => self.changed(true)?,
                hbs_record::ArmState::Disarmed => self.changed(false)?,
                _ => {}
            }
        }
        Ok(())
    }
    pub(crate) fn changed(&mut self, armed: bool) -> Result<(), CliError> {
        if armed != self.armed {
            self.port
                .prevent_sleep(armed)
                .map_err(crate::engine_control::failure)?;
            self.armed = armed;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "fixtures/console_tests.rs"]
mod tests;

#[cfg(windows)]
mod native {
    use super::*;
    use std::ffi::c_void;
    use windows::{
        Win32::{
            Foundation::HANDLE,
            System::{
                Console::{
                    CTRL_BREAK_EVENT, CTRL_C_EVENT, CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT,
                    CTRL_SHUTDOWN_EVENT, SetConsoleCtrlHandler,
                },
                Power::{
                    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
                    HPOWERNOTIFY, PowerRegisterSuspendResumeNotification,
                    PowerUnregisterSuspendResumeNotification, SetThreadExecutionState,
                },
            },
            UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMSUSPEND},
        },
        core::BOOL,
    };

    unsafe extern "system" fn console(kind: u32) -> BOOL {
        let signal = match kind {
            CTRL_C_EVENT => ConsoleSignal::Interrupt,
            CTRL_BREAK_EVENT => ConsoleSignal::Break,
            CTRL_CLOSE_EVENT => ConsoleSignal::Close,
            CTRL_LOGOFF_EVENT => ConsoleSignal::Logoff,
            CTRL_SHUTDOWN_EVENT => ConsoleSignal::Shutdown,
            _ => return BOOL(0),
        };
        deliver(signal);
        BOOL(1)
    }

    unsafe extern "system" fn power(
        _context: *const c_void,
        kind: u32,
        _setting: *const c_void,
    ) -> u32 {
        if kind == PBT_APMSUSPEND {
            deliver(ConsoleSignal::Suspend);
        }
        0
    }

    pub(crate) struct ConsoleGuard {
        handle: Option<HPOWERNOTIFY>,
        _parameters: Box<DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS>,
        bridge: Arc<RunBridge>,
        installed: bool,
    }

    impl ConsoleGuard {
        pub(crate) fn install(bridge: Arc<RunBridge>) -> Result<Self, CliError> {
            let mut listener = LISTENER
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if listener.as_ref().and_then(Weak::upgrade).is_some() {
                return Err(crate::engine_control::failure(
                    "console owner already exists",
                ));
            }
            unsafe { SetConsoleCtrlHandler(Some(console), true) }.map_err(|error| {
                crate::engine_control::failure(format!("SetConsoleCtrlHandler: {error}"))
            })?;
            let mut parameters = Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
                Callback: Some(power),
                Context: std::ptr::null_mut(),
            });
            let mut handle = std::ptr::null_mut();
            let result = unsafe {
                PowerRegisterSuspendResumeNotification(
                    DEVICE_NOTIFY_CALLBACK,
                    HANDLE((&mut *parameters as *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast()),
                    &mut handle,
                )
            };
            if result.0 != 0 {
                let removed = unsafe { SetConsoleCtrlHandler(Some(console), false) };
                return Err(crate::engine_control::failure(format!(
                    "PowerRegisterSuspendResumeNotification: {}; console removal: {removed:?}",
                    result.0
                )));
            }
            *listener = Some(Arc::downgrade(&bridge));
            Ok(Self {
                handle: Some(HPOWERNOTIFY(handle as isize)),
                _parameters: parameters,
                bridge,
                installed: true,
            })
        }

        pub(crate) fn close(&mut self) -> Result<(), CliError> {
            self.bridge.complete();
            let power = self
                .handle
                .take()
                .map(|handle| unsafe { PowerUnregisterSuspendResumeNotification(handle) });
            let console = if std::mem::take(&mut self.installed) {
                unsafe { SetConsoleCtrlHandler(Some(console), false) }
            } else {
                Ok(())
            };
            *LISTENER
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
            if power.is_some_and(|error| error.0 != 0) || console.is_err() {
                let power = power.map_or_else(|| "-".to_owned(), |error| error.0.to_string());
                let console = console
                    .err()
                    .map_or_else(|| "-".to_owned(), |e| e.to_string());
                return Err(crate::engine_control::failure(format!(
                    "notification removal: power={power}, console={console}"
                )));
            }
            Ok(())
        }
    }

    impl Drop for ConsoleGuard {
        fn drop(&mut self) {
            if (self.installed || self.handle.is_some())
                && let Err(error) = self.close()
            {
                use std::io::Write;
                let _not_reported = writeln!(
                    crate::run_bridge::Diagnostics(self.bridge.clone()),
                    "{}",
                    crate::engine_control::error_message_in(
                        crate::presentation::language(),
                        &error
                    )
                );
            }
        }
    }

    #[derive(Default)]
    pub(crate) struct SystemPower;
    impl PowerPort for SystemPower {
        fn prevent_sleep(&mut self, armed: bool) -> Result<(), String> {
            let flags = if armed {
                ES_CONTINUOUS | ES_SYSTEM_REQUIRED
            } else {
                ES_CONTINUOUS
            };
            if unsafe { SetThreadExecutionState(flags) }.0 == 0 {
                Err(format!(
                    "SetThreadExecutionState: {}",
                    std::io::Error::last_os_error()
                ))
            } else {
                Ok(())
            }
        }
    }
}

#[cfg(windows)]
pub(crate) use native::{ConsoleGuard, SystemPower};

#[cfg(not(windows))]
pub(crate) struct ConsoleGuard;
#[cfg(not(windows))]
impl ConsoleGuard {
    pub(crate) fn install(_: Arc<RunBridge>) -> Result<Self, CliError> {
        Err(crate::engine_control::failure(
            "Windows console and power notifications are unavailable",
        ))
    }
    pub(crate) fn close(&mut self) -> Result<(), CliError> {
        Ok(())
    }
}
#[cfg(not(windows))]
#[derive(Default)]
pub(crate) struct SystemPower;
#[cfg(not(windows))]
impl PowerPort for SystemPower {
    fn prevent_sleep(&mut self, _: bool) -> Result<(), String> {
        Err("Windows power requests are unavailable".to_owned())
    }
}
