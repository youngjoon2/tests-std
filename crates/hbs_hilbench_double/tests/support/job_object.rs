//! Small Windows test supervisor boundary, using documented kernel32 Job APIs.
//! Own handles only; never enumerate processes or windows.
//! API layout/semantics: Microsoft Learn, SetInformationJobObject,
//! JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECT_ASSOCIATE_COMPLETION_PORT,
//! TerminateJobObject. Written here without importing another implementation.
use std::{
    ffi::c_void,
    io,
    mem::size_of,
    ptr::null_mut,
    time::{Duration, Instant},
};
type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    min: usize,
    max: usize,
    active: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}
#[repr(C)]
#[derive(Default)]
struct Limits {
    basic: BasicLimits,
    io: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process: usize,
    peak_job: usize,
}
#[repr(C)]
struct Port {
    key: Handle,
    port: Handle,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: Handle, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, size: u32) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
    fn CreateIoCompletionPort(file: Handle, existing: Handle, key: usize, threads: u32) -> Handle;
    fn GetQueuedCompletionStatus(
        port: Handle,
        bytes: *mut u32,
        key: *mut usize,
        overlapped: *mut Handle,
        ms: u32,
    ) -> i32;
    fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    fn CloseHandle(handle: Handle) -> i32;
}
struct Owned(Handle);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub struct Tree {
    job: Owned,
    port: Owned,
}
pub fn wait(handle: Handle, ms: u32) -> bool {
    unsafe { WaitForSingleObject(handle, ms) == 0 }
}
fn check(ok: i32) {
    assert_ne!(ok, 0, "Windows test Job: {}", io::Error::last_os_error());
}
impl Tree {
    pub fn new() -> Self {
        // SAFETY: null security/name, valid repr(C) buffers and owned handles.
        unsafe {
            let job = Owned(CreateJobObjectW(null_mut(), std::ptr::null()));
            assert!(
                !job.0.is_null(),
                "create test Job: {}",
                io::Error::last_os_error()
            );
            let limits = Limits {
                basic: BasicLimits {
                    flags: 0x2000,
                    ..Default::default()
                },
                ..Default::default()
            };
            check(SetInformationJobObject(
                job.0,
                9,
                (&limits as *const Limits).cast(),
                size_of::<Limits>() as u32,
            ));
            let port = Owned(CreateIoCompletionPort(-1_isize as Handle, null_mut(), 0, 1));
            assert!(
                !port.0.is_null(),
                "create test completion port: {}",
                io::Error::last_os_error()
            );
            let association = Port {
                key: job.0,
                port: port.0,
            };
            check(SetInformationJobObject(
                job.0,
                7,
                (&association as *const Port).cast(),
                size_of::<Port>() as u32,
            ));
            Self { job, port }
        }
    }
    pub fn assign(&self, process: Handle) -> io::Result<()> {
        if unsafe { AssignProcessToJobObject(self.job.0, process) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    pub fn reap(&self, limit: Duration) -> io::Result<()> {
        if unsafe { TerminateJobObject(self.job.0, 99) } == 0 {
            let error = io::Error::last_os_error();
            return Err(io::Error::new(
                error.kind(),
                format!("terminating owned test Job: {error}"),
            ));
        }
        self.wait_empty(limit)
    }

    fn wait_empty(&self, limit: Duration) -> io::Result<()> {
        let deadline = Instant::now() + limit;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "waiting for owned test Job to become empty: deadline exceeded",
                ));
            }
            let (message, key) = self
                .next_completion(remaining.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32)?;
            if message == 4 {
                // JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO
                if key != self.job.0 as usize {
                    return Err(io::Error::other(
                        "waiting for owned test Job to become empty: wrong completion key",
                    ));
                }
                return Ok(());
            }
        }
    }

    fn next_completion(&self, ms: u32) -> io::Result<(u32, usize)> {
        let (mut message, mut key, mut process) = (0, 0, null_mut());
        let ok = unsafe {
            GetQueuedCompletionStatus(self.port.0, &mut message, &mut key, &mut process, ms)
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            return Err(io::Error::new(
                error.kind(),
                format!("waiting for owned test Job to become empty: {error}"),
            ));
        }
        Ok((message, key))
    }
}

#[test]
fn empty_completion_queue_timeout_returns_wait_context() {
    // No process was assigned, so this fresh port has no completion to read.
    // Exercise GetQueuedCompletionStatus's real WAIT_TIMEOUT, not just the
    // already-expired-deadline branch. The caller must receive an error rather
    // than panic here, so it can append the test name and worker diagnostics.
    let error = Tree::new()
        .next_completion(1)
        .expect_err("an empty completion queue must time out");
    let message = error.to_string();
    assert!(
        message.contains("waiting for owned test Job to become empty"),
        "{message}"
    );
    assert!(message.contains("os error 258"), "{message}");
}
