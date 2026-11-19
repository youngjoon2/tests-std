//! Windows job objects: the owned process trees of the supervisor and of `run_bounded`.
//!
//! Documented kernel32 calls only, on handles this crate created or pinned itself. It never
//! looks a process up by name, never reads windows and never touches a process that is not a
//! member of its own job. Job completion messages are not used: Windows does not guarantee them
//! (Microsoft Learn, `JOBOBJECT_ASSOCIATE_COMPLETION_PORT`; `docs/interfaces/hbs_rpc.md` records
//! the same), so emptiness is asked from the job's member list.
//!
//! Layouts and constants: Microsoft Learn, `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
//! `JOBOBJECT_BASIC_PROCESS_ID_LIST`, `THREADENTRY32`, `QueryInformationJobObject`,
//! `IsProcessInJob`, `TerminateJobObject`, `CreateToolhelp32Snapshot`, `ResumeThread`.

use std::{
    ffi::c_void,
    fmt, io,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    ptr,
    time::{Duration, Instant},
};

type Handle = *mut c_void;
type Bool = i32;

/// `CREATE_NO_WINDOW`: a console program gets no visible console window.
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// `CREATE_SUSPENDED`: the initial thread waits for `ResumeThread`.
pub(crate) const CREATE_SUSPENDED: u32 = 0x0000_0004;
/// Exit code of every process a reap ends.
pub(crate) const REAPED_EXIT_CODE: u32 = 99;

const JOB_OBJECT_BASIC_PROCESS_ID_LIST: i32 = 3;
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const PROCESS_TERMINATE: u32 = 0x0000_0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x0000_1000;
const THREAD_SUSPEND_RESUME: u32 = 0x0000_0002;
const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;
const WAIT_OBJECT_0: u32 = 0x0000_0000;
const WAIT_TIMEOUT: u32 = 0x0000_0102;
/// The longest single wait; `0xFFFF_FFFF` would be `INFINITE`.
const LONGEST_WAIT_MS: u32 = 0xFFFF_FFFE;
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_INVALID_PARAMETER: i32 = 87;
const ERROR_MORE_DATA: i32 = 234;
/// `INVALID_HANDLE_VALUE`, the failure value of `CreateToolhelp32Snapshot`.
const INVALID_HANDLE_VALUE: isize = -1;

#[repr(C)]
#[derive(Default)]
struct BasicLimits {
    per_process_user_time: i64,
    per_job_user_time: i64,
    flags: u32,
    minimum_working_set: usize,
    maximum_working_set: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

#[repr(C)]
#[derive(Default)]
struct ExtendedLimits {
    basic: BasicLimits,
    io_counters: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process_memory: usize,
    peak_job_memory: usize,
}

/// One identifier slot: a partial list is enough, the reap takes one member at a time.
#[repr(C)]
struct ProcessIdList {
    assigned: u32,
    listed: u32,
    ids: [usize; 1],
}

#[repr(C)]
#[derive(Default)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    thread_id: u32,
    owner_process_id: u32,
    base_priority: i32,
    delta_priority: i32,
    flags: u32,
}

const EXTENDED_LIMITS_SIZE: u32 = size_of::<ExtendedLimits>() as u32;
const PROCESS_ID_LIST_SIZE: u32 = size_of::<ProcessIdList>() as u32;
const THREAD_ENTRY_SIZE: u32 = size_of::<ThreadEntry>() as u32;
const _: () = assert!(size_of::<ThreadEntry>() == 28);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, length: u32) -> Bool;
    fn QueryInformationJobObject(
        job: Handle,
        class: i32,
        info: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> Bool;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> Bool;
    fn TerminateJobObject(job: Handle, exit_code: u32) -> Bool;
    fn IsProcessInJob(process: Handle, job: Handle, result: *mut Bool) -> Bool;
    fn OpenProcess(access: u32, inherit: Bool, process_id: u32) -> Handle;
    fn TerminateProcess(process: Handle, exit_code: u32) -> Bool;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn CreateToolhelp32Snapshot(flags: u32, process_id: u32) -> Handle;
    fn Thread32First(snapshot: Handle, entry: *mut ThreadEntry) -> Bool;
    fn Thread32Next(snapshot: Handle, entry: *mut ThreadEntry) -> Bool;
    fn OpenThread(access: u32, inherit: Bool, thread_id: u32) -> Handle;
    fn ResumeThread(thread: Handle) -> u32;
}

/// What the job's member list said the last time it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Members {
    /// The list was not asked yet.
    NotAsked,
    /// No process is assigned.
    Empty,
    /// Processes are counted as assigned but none is listed: a member is leaving right now.
    Changing,
    /// This process is a member (the first one listed).
    Process(u32),
}

impl fmt::Display for Members {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Members::NotAsked => f.write_str("the member list was not asked"),
            Members::Empty => f.write_str("no member"),
            Members::Changing => f.write_str("a member was leaving"),
            Members::Process(pid) => write!(f, "process {pid} was still a member"),
        }
    }
}

/// Why a reap did not end with an empty job.
#[derive(Debug)]
pub(crate) enum ReapError {
    /// A Windows call failed; `step` says what was being done.
    Os {
        step: &'static str,
        error: io::Error,
    },
    /// The reap limit passed before the job was seen empty.
    LimitPassed { last: Members },
}

impl fmt::Display for ReapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReapError::Os { step, error } => write!(f, "{step}: {error}"),
            ReapError::LimitPassed { last } => write!(
                f,
                "waiting for the owned tree to become empty: the reap limit passed ({last})"
            ),
        }
    }
}

fn os(step: &'static str) -> ReapError {
    ReapError::Os {
        step,
        error: io::Error::last_os_error(),
    }
}

/// A job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`: when its only handle closes (this value is
/// dropped, or the process holding it ends for any reason), Windows ends every member.
pub(crate) struct Job {
    handle: OwnedHandle,
}

impl Job {
    pub(crate) fn new() -> io::Result<Job> {
        // SAFETY: null security attributes and name are allowed; the returned handle is new and
        // owned here; the limit structure has the documented layout and lives for the call.
        unsafe {
            let raw = CreateJobObjectW(ptr::null(), ptr::null());
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let handle = OwnedHandle::from_raw_handle(raw);
            let mut limits = ExtendedLimits::default();
            limits.basic.flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let set = SetInformationJobObject(
                handle.as_raw_handle(),
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                (&raw const limits).cast(),
                EXTENDED_LIMITS_SIZE,
            );
            if set == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Job { handle })
        }
    }

    /// Makes `process` a member. Every process it creates from then on is a member too.
    pub(crate) fn assign(&self, process: RawHandle) -> io::Result<()> {
        // SAFETY: both handles are valid for the call; the caller owns the process handle.
        if unsafe { AssignProcessToJobObject(self.handle.as_raw_handle(), process) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Ends every member and waits until the job has none, giving up at `deadline`.
    ///
    /// The deadline is checked before every look at the member list, so a deadline that has
    /// already passed fails even for an empty job.
    pub(crate) fn reap_by(&self, deadline: Instant) -> Result<(), ReapError> {
        // SAFETY: the job handle is owned by `self`.
        if unsafe { TerminateJobObject(self.handle.as_raw_handle(), REAPED_EXIT_CODE) } == 0 {
            return Err(os("terminating the owned tree"));
        }
        let mut last = Members::NotAsked;
        loop {
            if Instant::now() >= deadline {
                return Err(ReapError::LimitPassed { last });
            }
            last = self.members()?;
            match last {
                Members::NotAsked => {}
                Members::Empty => return Ok(()),
                // A member is being removed right now; ask again. Bounded by the deadline.
                Members::Changing => std::thread::yield_now(),
                Members::Process(pid) => {
                    if !self.end_member(pid, deadline)? {
                        return Err(ReapError::LimitPassed { last });
                    }
                }
            }
        }
    }

    /// Pins `pid`, makes sure it is still a member, ends it and waits for it. Returns false
    /// when the deadline passed while waiting.
    fn end_member(&self, pid: u32, deadline: Instant) -> Result<bool, ReapError> {
        // SAFETY: the opened handle is owned below; every call gets valid handles and buffers.
        unsafe {
            let raw = OpenProcess(
                SYNCHRONIZE | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            );
            if raw.is_null() {
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER) {
                    // The member ended between the list and the open; ask the list again.
                    return Ok(true);
                }
                return Err(ReapError::Os {
                    step: "opening a member of the owned tree",
                    error,
                });
            }
            let process = OwnedHandle::from_raw_handle(raw);
            let mut member: Bool = 0;
            if IsProcessInJob(
                process.as_raw_handle(),
                self.handle.as_raw_handle(),
                &mut member,
            ) == 0
            {
                return Err(os("checking a member of the owned tree"));
            }
            if member == 0 {
                // The identifier now names a process outside the job: never touch it.
                return Ok(true);
            }
            if TerminateProcess(process.as_raw_handle(), REAPED_EXIT_CODE) == 0 {
                let error = io::Error::last_os_error();
                // Access denied: the process is already exiting; wait for it below.
                if error.raw_os_error() != Some(ERROR_ACCESS_DENIED) {
                    return Err(ReapError::Os {
                        step: "ending a member of the owned tree",
                        error,
                    });
                }
            }
            wait_process(process.as_raw_handle(), deadline).map_err(|error| ReapError::Os {
                step: "waiting for a member of the owned tree",
                error,
            })
        }
    }

    pub(crate) fn members(&self) -> Result<Members, ReapError> {
        let mut list = ProcessIdList {
            assigned: 0,
            listed: 0,
            ids: [0],
        };
        // SAFETY: the buffer has the documented layout and the size passed.
        let ok = unsafe {
            QueryInformationJobObject(
                self.handle.as_raw_handle(),
                JOB_OBJECT_BASIC_PROCESS_ID_LIST,
                (&raw mut list).cast(),
                PROCESS_ID_LIST_SIZE,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            // More members than slots: the first one is listed, which is all a reap needs.
            if error.raw_os_error() != Some(ERROR_MORE_DATA) || list.listed != 1 {
                return Err(ReapError::Os {
                    step: "asking the owned tree for its members",
                    error,
                });
            }
        }
        match (list.listed, list.assigned) {
            (0, 0) => Ok(Members::Empty),
            (0, _) => Ok(Members::Changing),
            (1, _) => match u32::try_from(list.ids[0]) {
                Ok(pid) => Ok(Members::Process(pid)),
                Err(error) => Err(ReapError::Os {
                    step: "reading a member identifier of the owned tree",
                    error: io::Error::other(error),
                }),
            },
            (listed, _) => Err(ReapError::Os {
                step: "asking the owned tree for its members",
                error: io::Error::other(format!("{listed} identifiers listed in one slot")),
            }),
        }
    }
}

/// `from + limit`, or a panic naming the limit when it does not fit the monotonic clock.
pub(crate) fn deadline_after(from: Instant, limit: Duration) -> Instant {
    match from.checked_add(limit) {
        Some(deadline) => deadline,
        None => panic!("the limit {limit:?} does not fit the monotonic clock"),
    }
}

/// Waits until the process behind `process` has ended (true) or `deadline` passed (false).
pub(crate) fn wait_process(process: RawHandle, deadline: Instant) -> io::Result<bool> {
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        // Round up, so that a timeout is never reported before the deadline.
        let ms = remaining.as_nanos().div_ceil(1_000_000);
        let ms = u32::try_from(ms).map_or(LONGEST_WAIT_MS, |ms| ms.min(LONGEST_WAIT_MS));
        // SAFETY: the caller keeps the handle open for the call.
        match unsafe { WaitForSingleObject(process, ms) } {
            WAIT_OBJECT_0 => return Ok(true),
            WAIT_TIMEOUT if Instant::now() >= deadline => return Ok(false),
            WAIT_TIMEOUT => {}
            _ => return Err(io::Error::last_os_error()),
        }
    }
}

/// Resumes the initial thread of a process created with `CREATE_SUSPENDED`.
///
/// `std::process::Child` does not keep the thread handle, so the thread is found in a thread
/// snapshot by its owner process; only that one thread is opened.
pub(crate) fn resume_initial_thread(pid: u32) -> io::Result<()> {
    // SAFETY: the snapshot and thread handles are owned below; the entry has the documented
    // layout and its size field is set before the first call.
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if raw as isize == INVALID_HANDLE_VALUE || raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = ThreadEntry {
            size: THREAD_ENTRY_SIZE,
            ..ThreadEntry::default()
        };
        if Thread32First(snapshot.as_raw_handle(), &mut entry) == 0 {
            return Err(io::Error::last_os_error());
        }
        loop {
            if entry.owner_process_id == pid {
                let raw = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.thread_id);
                if raw.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let thread = OwnedHandle::from_raw_handle(raw);
                if ResumeThread(thread.as_raw_handle()) == u32::MAX {
                    return Err(io::Error::last_os_error());
                }
                return Ok(());
            }
            if Thread32Next(snapshot.as_raw_handle(), &mut entry) == 0 {
                let error = io::Error::last_os_error();
                return Err(io::Error::new(
                    error.kind(),
                    format!("no thread of process {pid} in the thread snapshot: {error}"),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_job_is_reaped_without_completion_messages() {
        let job = Job::new().unwrap();
        assert_eq!(job.members().unwrap(), Members::Empty);
        job.reap_by(Instant::now() + Duration::from_secs(10))
            .unwrap();
        // A second reap of the same job is the same answer.
        job.reap_by(Instant::now() + Duration::from_secs(10))
            .unwrap();
    }

    #[test]
    fn a_passed_deadline_fails_before_the_list_is_asked() {
        let job = Job::new().unwrap();
        let error = job.reap_by(Instant::now()).unwrap_err();
        assert!(
            matches!(
                error,
                ReapError::LimitPassed {
                    last: Members::NotAsked
                }
            ),
            "{error:?}"
        );
        assert!(error.to_string().contains("reap limit passed"), "{error}");
    }

    #[test]
    fn a_wait_on_a_live_handle_ends_at_its_deadline() {
        // The job handle is never signaled, so the wait can only end by its deadline.
        let job = Job::new().unwrap();
        let start = Instant::now();
        let deadline = start + Duration::from_millis(20);
        assert!(!wait_process(job.handle.as_raw_handle(), deadline).unwrap());
        assert!(Instant::now() >= deadline);
    }
}
