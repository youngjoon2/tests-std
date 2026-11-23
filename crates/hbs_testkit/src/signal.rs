//! Named, bounded process-test barriers. They synchronize on events, never on sleeps.
use std::{
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

static SERIAL: AtomicU64 = AtomicU64::new(0);
const PREFIX: &str = "Local\\hbs-testkit-signal-";
const MODIFY_AND_WAIT: u32 = 0x0010_0002;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        attributes: *const c_void,
        manual: i32,
        initial: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
    fn SetEvent(event: *mut c_void) -> i32;
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
}

pub struct TestSignal {
    handle: OwnedHandle,
    name: String,
}

fn wide(name: &str) -> io::Result<Vec<u16>> {
    if name.contains('\0') || !name.starts_with(PREFIX) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a testkit signal name",
        ));
    }
    Ok(name.encode_utf16().chain(Some(0)).collect())
}

impl TestSignal {
    pub fn new() -> io::Result<Self> {
        let number = SERIAL.fetch_add(1, Ordering::Relaxed);
        let name = format!("{PREFIX}{}-{number}", std::process::id());
        let text = wide(&name)?;
        // SAFETY: the terminated name lives for this call; no inherited security attributes.
        let raw = unsafe { CreateEventW(std::ptr::null(), 1, 0, text.as_ptr()) };
        let status = io::Error::last_os_error();
        let signal = Self::owned(name, raw)?;
        if status.raw_os_error() == Some(183) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "testkit signal name already exists",
            ));
        }
        Ok(signal)
    }

    pub fn open(name: &str) -> io::Result<Self> {
        let text = wide(name)?;
        // SAFETY: the terminated name lives for the call; the returned handle is owned here.
        let raw = unsafe { OpenEventW(MODIFY_AND_WAIT, 0, text.as_ptr()) };
        Self::owned(name.to_owned(), raw)
    }

    fn owned(name: String, raw: *mut c_void) -> io::Result<Self> {
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateEventW/OpenEventW returned a fresh owned handle, closed once by RAII.
        Ok(Self {
            name,
            handle: unsafe { OwnedHandle::from_raw_handle(raw) },
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set(&self) -> io::Result<()> {
        // SAFETY: the owned event handle stays live for the call.
        if unsafe { SetEvent(self.handle.as_raw_handle()) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn wait(&self, limit: Duration) -> io::Result<bool> {
        let millis = u32::try_from(limit.as_nanos().div_ceil(1_000_000))
            .ok()
            .filter(|millis| *millis < u32::MAX)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "signal wait limit is too large",
                )
            })?;
        // SAFETY: the owned handle stays live and the wait is finite, including zero.
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), millis) } {
            0 => Ok(true),
            0x102 => Ok(false),
            _ => Err(io::Error::last_os_error()),
        }
    }
}
