//! Windows job objects: the owned process trees of the supervisor and of `run_bounded`.
//!
//! Documented kernel32 calls only, on handles this crate created or pinned itself. It never
//! looks a process up by name, never reads windows and never touches a process that is not a
//! member of its own job. Job completion messages are not used: Windows does not guarantee them
//! (Microsoft Learn, `JOBOBJECT_ASSOCIATE_COMPLETION_PORT`; `docs/interfaces/hbs_rpc.md` records
//! the same), so the members are asked from the job's member list.
//!
//! The member list alone does not say that a member's handles are closed: a terminated member
//! leaves the list before Windows has closed its handles (package S1-F1 saw the list empty right
//! after `TerminateJobObject` returned in each of 400 runs, while the member's exclusively opened
//! file was still locked). The process object does say it: Windows closes every handle a process
//! opened before it signals the process (Microsoft Learn, `ExitProcess`, remarks, steps 6 and 8;
//! `TerminateProcess`, remarks: wait on the process handle to be sure it has terminated). So a
//! reap pins each member with a handle of its own before it ends any, ends each one through that
//! handle and waits on it.
//!
//! Layouts and constants: Microsoft Learn, `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
//! `JOBOBJECT_BASIC_PROCESS_ID_LIST`, `PSS_THREAD_ENTRY`, `QueryInformationJobObject`,
//! `IsProcessInJob`, `TerminateProcess`, `PssCaptureSnapshot`, `PssWalkSnapshot`,
//! `GetProcessIdOfThread`, `ResumeThread`.

use std::{
    ffi::c_void,
    fmt, io,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    process::Child,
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
const THREAD_QUERY_LIMITED_INFORMATION: u32 = 0x0000_0800;
const PSS_CAPTURE_THREADS: u32 = 0x0000_0080;
const PSS_WALK_THREADS: i32 = 3;
const WAIT_OBJECT_0: u32 = 0x0000_0000;
const WAIT_TIMEOUT: u32 = 0x0000_0102;
/// The longest single wait; `0xFFFF_FFFF` would be `INFINITE`.
const LONGEST_WAIT_MS: u32 = 0xFFFF_FFFE;
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_INVALID_PARAMETER: i32 = 87;
const ERROR_MORE_DATA: i32 = 234;
const ERROR_SUCCESS: u32 = 0;
const ERROR_NO_MORE_ITEMS: u32 = 259;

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

/// `FILETIME`: two `u32` halves.
type FileTime = [u32; 2];

/// `PSS_THREAD_ENTRY`. Only the identifier and the suspend count are read; the other fields
/// place them.
#[repr(C)]
struct ThreadEntry {
    exit_status: u32,
    teb: usize,
    process_id: u32,
    thread_id: u32,
    affinity: usize,
    priority: i32,
    base_priority: i32,
    last_syscall_argument: usize,
    last_syscall_number: u16,
    created: FileTime,
    exited: FileTime,
    kernel_time: FileTime,
    user_time: FileTime,
    start_address: usize,
    captured: FileTime,
    flags: i32,
    suspend_count: u16,
    context_size: u16,
    context: usize,
}

const EXTENDED_LIMITS_SIZE: u32 = size_of::<ExtendedLimits>() as u32;
const THREAD_ENTRY_SIZE: u32 = size_of::<ThreadEntry>() as u32;
const _: () = assert!(size_of::<ThreadEntry>() == 120);
/// `JOBOBJECT_BASIC_PROCESS_ID_LIST` is two `u32` counts followed by `usize` identifiers. On this
/// 64-bit target the two counts fill exactly the first `usize`, so a list is read into a `usize`
/// buffer: the counts in slot 0, the identifiers from slot 1 on.
const _: () = assert!(size_of::<usize>() == 2 * size_of::<u32>());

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
    fn IsProcessInJob(process: Handle, job: Handle, result: *mut Bool) -> Bool;
    fn OpenProcess(access: u32, inherit: Bool, process_id: u32) -> Handle;
    fn TerminateProcess(process: Handle, exit_code: u32) -> Bool;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetCurrentProcess() -> Handle;
    fn PssCaptureSnapshot(
        process: Handle,
        flags: u32,
        context_flags: u32,
        snapshot: *mut Handle,
    ) -> u32;
    fn PssFreeSnapshot(process: Handle, snapshot: Handle) -> u32;
    fn PssWalkMarkerCreate(allocator: *const c_void, marker: *mut Handle) -> u32;
    fn PssWalkMarkerFree(marker: Handle) -> u32;
    fn PssWalkSnapshot(
        snapshot: Handle,
        class: i32,
        marker: Handle,
        buffer: *mut c_void,
        length: u32,
    ) -> u32;
    fn GetProcessIdOfThread(thread: Handle) -> u32;
    fn OpenThread(access: u32, inherit: Bool, thread_id: u32) -> Handle;
    fn ResumeThread(thread: Handle) -> u32;
}

/// How far a reap had come when its limit passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Members {
    /// The list was not asked yet.
    NotAsked,
    /// The list counted more members than its buffer had room for; it was to be asked again
    /// with room.
    Incomplete { listed: usize, assigned: usize },
    /// Every member listed so far was seen ended; the list was to be asked again.
    SeenEnded { count: usize },
    /// This member has not yet been observed to exit.
    Ending(u32),
}

impl fmt::Display for Members {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Members::NotAsked => f.write_str("the member list was not asked"),
            Members::Incomplete { listed, assigned } => write!(
                f,
                "the member list counted {assigned} members but held {listed}"
            ),
            Members::SeenEnded { count } => write!(
                f,
                "{count} members were seen ended and the list was not asked again"
            ),
            Members::Ending(pid) => write!(f, "process {pid} has not been observed to exit"),
        }
    }
}

/// Why a reap did not end with every member seen ended.
#[derive(Debug)]
pub(crate) enum ReapError {
    /// A Windows call failed; `step` says what was being done.
    Os {
        step: &'static str,
        error: io::Error,
    },
    /// The reap limit passed before every member was seen ended.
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

fn listing_failed(error: io::Error) -> ReapError {
    ReapError::Os {
        step: "asking the owned tree for its members",
        error,
    }
}

/// The member list as one call returned it.
struct Listing {
    /// The identifiers the buffer held.
    ids: Vec<u32>,
    /// How many members the job counted: more than `ids` holds when the buffer was too small,
    /// or when a counted member is already ending and no longer listed.
    assigned: usize,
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

    /// Ends every member and returns once each member it ended has been seen ended through a
    /// handle of its own, giving up at `deadline`. The files and folders those members held are
    /// free then (see the module comment).
    ///
    /// Each round asks for the whole member list and pins every listed member it has not seen
    /// end, before it ends any: ending one member can end others (one may hold the last handle
    /// of a nested job that kills on close), and those must already be pinned to be waited for.
    /// Then it ends the pinned members through their handles and waits on each. It returns when
    /// every listed member is one it has seen end, an empty list included. A member that began
    /// to end by itself and left the list before a round pinned it is not waited for.
    ///
    /// The deadline is checked before every look at the member list, so a deadline that has
    /// already passed fails even for an empty job.
    pub(crate) fn reap_by(&self, deadline: Instant) -> Result<(), ReapError> {
        self.finish_by(deadline, true)
    }

    /// Pins members as in reaping, but waits for each to exit without ending it.
    pub(crate) fn wait_by(&self, deadline: Instant) -> Result<(), ReapError> {
        self.finish_by(deadline, false)
    }

    fn finish_by(&self, deadline: Instant, terminate: bool) -> Result<(), ReapError> {
        // Members seen ended. Their handles stay open until the reap returns, so a listed
        // identifier equal to one of them still names that same, ended process.
        let mut ended: Vec<(u32, OwnedHandle)> = Vec::new();
        let mut room = 1;
        let mut last = Members::NotAsked;
        loop {
            if Instant::now() >= deadline {
                return Err(ReapError::LimitPassed { last });
            }
            let listing = self.list(room)?;
            // Microsoft Learn, JOBOBJECT_BASIC_PROCESS_ID_LIST: when the list is shorter than the
            // count, the buffer may have been too small. Then ask again with room for every
            // counted member before pinning, so that no member is ended before all are pinned.
            // A list shorter than the count in a buffer with room for it is complete: the
            // members counted but not listed are already ending by themselves (package S1-F1
            // saw it with the conhost.exe of a console program that had exited), have no
            // identifier to pin, and are not waited for.
            if listing.ids.len() < listing.assigned && room < listing.assigned {
                last = Members::Incomplete {
                    listed: listing.ids.len(),
                    assigned: listing.assigned,
                };
                room = listing.assigned;
                continue;
            }
            let mut pinned = Vec::new();
            let mut unseen = false;
            for pid in listing.ids {
                if ended.iter().any(|(seen, _)| *seen == pid) {
                    continue;
                }
                unseen = true;
                if let Some(process) = self.pin(pid)? {
                    pinned.push((pid, process));
                }
            }
            if !unseen {
                return Ok(());
            }
            if terminate {
                for (_, process) in &pinned {
                    end_process(process)?;
                }
            }
            for (pid, process) in pinned {
                let seen_ended =
                    wait_process(process.as_raw_handle(), deadline).map_err(|error| {
                        ReapError::Os {
                            step: "waiting for a member of the owned tree",
                            error,
                        }
                    })?;
                if !seen_ended {
                    return Err(ReapError::LimitPassed {
                        last: Members::Ending(pid),
                    });
                }
                ended.push((pid, process));
            }
            last = Members::SeenEnded { count: ended.len() };
        }
    }

    /// A handle to the listed process `pid` while it is a member of this job. None when no
    /// process has that identifier any more, or when it now names a process outside the job:
    /// the member ended by itself and is gone, and the next list does not hold it.
    fn pin(&self, pid: u32) -> Result<Option<OwnedHandle>, ReapError> {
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
                    return Ok(None);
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
                return Ok(None);
            }
            Ok(Some(process))
        }
    }

    /// The member list, read into a buffer with room for `room` identifiers.
    fn list(&self, room: usize) -> Result<Listing, ReapError> {
        let mut buffer = vec![0_usize; room + 1];
        let length = u32::try_from(buffer.len() * size_of::<usize>())
            .map_err(|error| listing_failed(io::Error::other(error)))?;
        // SAFETY: the buffer has the documented layout (see the assertion at the top) and the
        // length passed.
        let ok = unsafe {
            QueryInformationJobObject(
                self.handle.as_raw_handle(),
                JOB_OBJECT_BASIC_PROCESS_ID_LIST,
                buffer.as_mut_ptr().cast(),
                length,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            // More members than room: the list is partial and the counts say how many there are.
            if error.raw_os_error() != Some(ERROR_MORE_DATA) {
                return Err(listing_failed(error));
            }
        }
        let counts = buffer[0].to_ne_bytes();
        let assigned = u32::from_ne_bytes([counts[0], counts[1], counts[2], counts[3]]);
        let listed = u32::from_ne_bytes([counts[4], counts[5], counts[6], counts[7]]);
        let (Ok(assigned), Ok(listed)) = (usize::try_from(assigned), usize::try_from(listed))
        else {
            return Err(listing_failed(io::Error::other(
                "a member count does not fit usize",
            )));
        };
        if listed > room {
            return Err(listing_failed(io::Error::other(format!(
                "{listed} identifiers listed in room for {room}"
            ))));
        }
        let ids = buffer[1..=listed]
            .iter()
            .map(|&id| u32::try_from(id))
            .collect::<Result<Vec<u32>, _>>()
            .map_err(|error| ReapError::Os {
                step: "reading a member identifier of the owned tree",
                error: io::Error::other(error),
            })?;
        Ok(Listing { ids, assigned })
    }
}

/// Ends the pinned process. A process that has already terminated refuses with access denied
/// (Microsoft Learn, `TerminateProcess`, remarks); it is waited for like the others.
fn end_process(process: &OwnedHandle) -> Result<(), ReapError> {
    end_root(process.as_raw_handle())
}

/// Ends just the process behind the owned handle; callers wait for its signal separately.
pub(crate) fn end_root(process: RawHandle) -> Result<(), ReapError> {
    // SAFETY: the caller owns the handle, opened with PROCESS_TERMINATE.
    if unsafe { TerminateProcess(process, REAPED_EXIT_CODE) } == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_ACCESS_DENIED) {
            return Err(ReapError::Os {
                step: "ending a member of the owned tree",
                error,
            });
        }
    }
    Ok(())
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

/// A process snapshot of the threads of one process. It copies no memory of that process.
struct ThreadSnapshot(Handle);

impl ThreadSnapshot {
    fn of(child: &Child) -> io::Result<ThreadSnapshot> {
        let mut snapshot = ptr::null_mut();
        // SAFETY: `child` owns the handle Windows gave its creator, which has every right; the
        // output is a snapshot handle.
        succeeded(unsafe {
            PssCaptureSnapshot(child.as_raw_handle(), PSS_CAPTURE_THREADS, 0, &mut snapshot)
        })?;
        Ok(ThreadSnapshot(snapshot))
    }
}

impl Drop for ThreadSnapshot {
    fn drop(&mut self) {
        // SAFETY: the snapshot belongs to this process and is freed once. As with a closed
        // handle, a drop has nobody to tell of a failure.
        unsafe { PssFreeSnapshot(GetCurrentProcess(), self.0) };
    }
}

/// The position of a walk through a snapshot.
struct WalkMarker(Handle);

impl WalkMarker {
    fn new() -> io::Result<WalkMarker> {
        let mut marker = ptr::null_mut();
        // SAFETY: a null allocator asks for the default one; the output is a marker.
        succeeded(unsafe { PssWalkMarkerCreate(ptr::null(), &mut marker) })?;
        Ok(WalkMarker(marker))
    }
}

impl Drop for WalkMarker {
    fn drop(&mut self) {
        // SAFETY: the marker is this value's own and freed once (as above).
        unsafe { PssWalkMarkerFree(self.0) };
    }
}

/// The Pss functions return their error instead of setting the last one.
fn succeeded(status: u32) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        return Ok(());
    }
    Err(io::Error::from_raw_os_error(i32::from_ne_bytes(
        status.to_ne_bytes(),
    )))
}

/// A thread of a child, as its snapshot saw it.
pub(crate) struct ChildThread {
    pub(crate) id: u32,
    pub(crate) suspended: bool,
}

/// The threads of `child` and of no other process. The cost follows that one process, not the
/// threads that run on the PC.
pub(crate) fn child_threads(child: &Child) -> io::Result<Vec<ChildThread>> {
    let snapshot = ThreadSnapshot::of(child)?;
    let marker = WalkMarker::new()?;
    let mut threads = Vec::new();
    loop {
        let mut entry = std::mem::MaybeUninit::<ThreadEntry>::uninit();
        // SAFETY: the snapshot and the marker are open; the buffer has the documented layout
        // and the length passed.
        let status = unsafe {
            PssWalkSnapshot(
                snapshot.0,
                PSS_WALK_THREADS,
                marker.0,
                entry.as_mut_ptr().cast(),
                THREAD_ENTRY_SIZE,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            return Ok(threads);
        }
        succeeded(status)?;
        // SAFETY: a successful walk wrote one whole entry.
        let entry = unsafe { entry.assume_init() };
        threads.push(ChildThread {
            id: entry.thread_id,
            suspended: entry.suspend_count > 0,
        });
    }
}

/// Resumes the thread `id` of `child`, which must be suspended.
pub(crate) fn resume_thread(child: &Child, id: u32) -> io::Result<()> {
    // SAFETY: the opened handle is owned below and has the rights each call needs.
    unsafe {
        let raw = OpenThread(
            THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
            0,
            id,
        );
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let thread = OwnedHandle::from_raw_handle(raw);
        // A thread that is gone frees its identifier for a thread of any process. The open
        // handle names one thread for good, and the child's own identifier stays its own while
        // `child` holds its handle.
        match GetProcessIdOfThread(thread.as_raw_handle()) {
            0 => return Err(io::Error::last_os_error()),
            owner if owner != child.id() => {
                return Err(io::Error::other(format!(
                    "thread {id} is not a thread of process {}",
                    child.id()
                )));
            }
            _ => {}
        }
        match ResumeThread(thread.as_raw_handle()) {
            u32::MAX => Err(io::Error::last_os_error()),
            0 => Err(io::Error::other(format!("thread {id} was not suspended"))),
            _ => Ok(()),
        }
    }
}

/// Resumes the thread a child created with `CREATE_SUSPENDED` waits on.
///
/// `std::process::Child` does not give that thread's handle, so it is found among the child's
/// own threads. A child without a suspended thread did not wait: an error, not a start.
fn resume_initial_thread(child: &Child) -> io::Result<()> {
    let waiting = child_threads(child)?
        .into_iter()
        .find(|thread| thread.suspended)
        .ok_or_else(|| {
            io::Error::other(format!("process {} has no suspended thread", child.id()))
        })?;
    resume_thread(child, waiting.id)
}

/// Lets a child created with `CREATE_SUSPENDED` run, once `join` made it a member of its job.
/// When either fails, only this child is ended and waited for; the error says so. It has not run,
/// unless another program resumed it: then it may have run even before it joined, and what it
/// started by then is no member of this job.
pub(crate) fn start_suspended(
    child: &mut Child,
    join: impl FnOnce(&Child) -> io::Result<()>,
) -> io::Result<()> {
    let Err(error) = join(child).and_then(|()| resume_initial_thread(child)) else {
        return Ok(());
    };
    let cleanup = child.kill().and_then(|()| child.wait());
    Err(io::Error::new(
        error.kind(),
        format!("{error}; it was ended ({cleanup:?})"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_job_is_reaped_without_completion_messages() {
        let job = Job::new().unwrap();
        let listing = job.list(1).unwrap();
        assert!(listing.ids.is_empty());
        assert_eq!(listing.assigned, 0);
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
