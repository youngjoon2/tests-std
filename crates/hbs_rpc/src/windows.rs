//! Windows lifecycle only. No process-name search or window inspection.
use crate::{Error, ErrorKind, Termination, rpc::Sink};
#[path = "windows/identity.rs"]
mod identity;
pub(crate) use identity::{child_stamp, containment, end_recorded, own_stamp, recorded_life};
use std::{
    ffi::c_void,
    io::{self, Write},
    mem::{offset_of, size_of},
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
        process::CommandExt,
    },
    process::{Child, Command},
    sync::{Arc, Mutex},
};
use windows::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS,
        ERROR_SUCCESS, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WIN32_ERROR,
    },
    System::{
        Diagnostics::ProcessSnapshotting::{
            HPSS, HPSSWALK, PSS_CAPTURE_THREADS, PSS_THREAD_ENTRY, PSS_WALK_THREADS,
            PssCaptureSnapshot, PssFreeSnapshot, PssWalkMarkerCreate, PssWalkMarkerFree,
            PssWalkSnapshot,
        },
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_BASIC_PROCESS_ID_LIST,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicProcessIdList,
            JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        },
        Threading::{
            CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, CREATE_SUSPENDED, GetCurrentProcess,
            GetProcessIdOfThread, INFINITE, OpenProcess, OpenThread,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            ResumeThread, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SUSPEND_RESUME,
            TerminateProcess, WaitForSingleObject,
        },
    },
};

// The windows crate gives SetStdHandle only with a feature this crate does not
// enable (Win32_System_Console). Microsoft Learn, SetStdHandle and GetStdHandle:
// STD_OUTPUT_HANDLE is (DWORD)-11, STD_ERROR_HANDLE is (DWORD)-12.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetStdHandle(std_handle: u32, handle: *mut c_void) -> i32;
    // Microsoft Learn, GetSystemWindowsDirectoryW (sysinfoapi.h): Kernel32,
    // UINT(LPWSTR, UINT). Direct binding avoids adding a protected windows feature.
    fn GetSystemWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
}
const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
const STD_ERROR_HANDLE: u32 = -12_i32 as u32;

pub(crate) fn system_root() -> Result<std::ffi::OsString, Error> {
    use std::os::windows::ffi::OsStringExt;
    let mut buffer = [0_u16; 32768];
    // SAFETY: the buffer has exactly the writable capacity passed to the OS.
    let count = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if count == 0 {
        return Err(os("read Windows directory", io::Error::last_os_error()));
    }
    if count as usize >= buffer.len() {
        return Err(os(
            "read Windows directory",
            "OS path exceeds the fixed buffer",
        ));
    }
    Ok(std::ffi::OsString::from_wide(&buffer[..count as usize]))
}

fn os(operation: &str, error: impl ToString) -> Error {
    Error::new(ErrorKind::OperatingSystem, operation, error)
}
fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}
// All callers supply a newly created, valid, uniquely owned Win32 handle.
unsafe fn owned(handle: HANDLE) -> OwnedHandle {
    unsafe { OwnedHandle::from_raw_handle(handle.0) }
}
/// A standard handle value that names no handle (absent or failed lookup).
fn no_handle(handle: RawHandle) -> bool {
    handle.is_null() || handle == INVALID_HANDLE_VALUE.0
}

struct Job {
    handle: OwnedHandle,
    finished: Mutex<bool>,
}

/// The member list as one query returned it.
#[derive(Debug, Eq, PartialEq)]
struct Listing {
    /// How many members the job counted. More than `ids` holds when the room
    /// was too small, or while a counted member is leaving the list.
    assigned: usize,
    /// The identifiers the query returned.
    ids: Vec<u32>,
}

/// `JOBOBJECT_BASIC_PROCESS_ID_LIST` is two `u32` counts and then `usize`
/// identifiers; the identifiers start this many `usize` slots in.
const LIST_HEADER: usize =
    offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList) / size_of::<usize>();

fn listing(
    query: windows::core::Result<()>,
    assigned: u32,
    listed: u32,
    ids: &[usize],
) -> Result<Listing, Error> {
    // ERROR_MORE_DATA: more members than room. The list is partial and its
    // counts say how many there are; the drain asks again with room for all
    // before it ends any. Every other failure is an error, never swallowed.
    if let Err(error) = query
        && (error.code() != ERROR_MORE_DATA.to_hresult() || listed == 0)
    {
        return Err(os("query owned tree", error));
    }
    let invalid = || os("query owned tree", "invalid returned identifier count");
    let listed = usize::try_from(listed).map_err(|_| invalid())?;
    let ids = ids
        .get(..listed)
        .ok_or_else(invalid)?
        .iter()
        .map(|&id| u32::try_from(id).map_err(|e| os("owned process identifier", e)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Listing {
        assigned: usize::try_from(assigned).map_err(|_| invalid())?,
        ids,
    })
}

impl Job {
    fn new(kill_on_close: bool) -> Result<Self, Error> {
        // SAFETY: unnamed non-inheritable handles; structures match the bindings.
        unsafe {
            let handle = owned(CreateJobObjectW(None, None).map_err(|e| os("create job", e))?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            if kill_on_close {
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            }
            SetInformationJobObject(
                raw(&handle),
                JobObjectExtendedLimitInformation,
                &limits as *const _ as _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .map_err(|e| os("set job limits", e))?;
            Ok(Self {
                handle,
                finished: Mutex::new(false),
            })
        }
    }
    /// Make `child` a member. Every process it creates from then on is one too.
    fn assign(&self, child: &Child) -> Result<(), Error> {
        // SAFETY: both handles are open for the call; `child` owns its own.
        unsafe { AssignProcessToJobObject(raw(&self.handle), HANDLE(child.as_raw_handle())) }
            .map_err(|e| os("assign owned tree", e))
    }
    fn terminate_and_wait(&self) -> Result<(), Error> {
        self.drain_members(|room| self.list(room))
    }
    /// End every member of the owned tree and wait for each one ended (see
    /// `drain`). `list` asks the member list; the tests inject answers there.
    /// Once a drain completed, later calls complete at once.
    fn drain_members(
        &self,
        list: impl FnMut(usize) -> Result<Listing, Error>,
    ) -> Result<(), Error> {
        let mut finished = crate::queue::lock(&self.finished);
        if *finished {
            return Ok(());
        }
        drain(&mut Owned { job: self, list })?;
        *finished = true;
        Ok(())
    }
    /// The member list, asked with room for `room` identifiers (at least 1).
    fn list(&self, room: usize) -> Result<Listing, Error> {
        let mut buffer = vec![0_usize; LIST_HEADER + room.max(1)];
        let length = u32::try_from(buffer.len() * size_of::<usize>())
            .map_err(|e| os("query owned tree", e))?;
        // SAFETY: the buffer is usize-aligned and holds the documented header
        // plus `room` identifiers; its length is passed.
        let query = unsafe {
            QueryInformationJobObject(
                Some(raw(&self.handle)),
                JobObjectBasicProcessIdList,
                buffer.as_mut_ptr().cast(),
                length,
                None,
            )
        };
        // SAFETY: the buffer starts with the structure's two counts and is at
        // least as large as the structure with one identifier.
        let (assigned, listed) = unsafe {
            let list = &*buffer.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>();
            (
                list.NumberOfAssignedProcesses,
                list.NumberOfProcessIdsInList,
            )
        };
        listing(query, assigned, listed, &buffer[LIST_HEADER..])
    }
    /// A handle to the listed process `pid` while it is a member of this job.
    /// None when the member is gone (it exited between the list and the open)
    /// or the identifier now names a process outside the job (recycled).
    fn pin(&self, pid: u32) -> Result<Option<OwnedHandle>, Error> {
        // SAFETY: the opened handle is owned below; every call gets valid
        // handles and a binding-sized result.
        unsafe {
            let process = match OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                false,
                pid,
            ) {
                Ok(handle) => owned(handle),
                Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Ok(None),
                Err(e) => return Err(os("open owned process", e)),
            };
            let mut member = windows::core::BOOL(0);
            IsProcessInJob(raw(&process), Some(raw(&self.handle)), &mut member)
                .map_err(|e| os("check owned process", e))?;
            // The queried PID was recycled. Never terminate or wait on it.
            Ok(member.as_bool().then_some(process))
        }
    }
}

/// The calls a drain makes on the members of one job: Windows calls on the
/// owned job (`Owned`), or a test's model of a tree.
trait Members {
    /// A member pinned through a handle of its own. While it is held, the
    /// member's identifier names that process and no other.
    type Pinned;
    /// The member list, asked with room for `room` identifiers.
    fn list(&mut self, room: usize) -> Result<Listing, Error>;
    /// The listed member `pid`, or None when it is gone or the identifier
    /// now names a process outside the job.
    fn pin(&mut self, pid: u32) -> Result<Option<Self::Pinned>, Error>;
    /// Ask the pinned member to end.
    fn end(&mut self, member: &Self::Pinned) -> Result<(), Error>;
    /// Return once the pinned member has ended (its process is signaled).
    fn wait(&mut self, member: &Self::Pinned) -> Result<(), Error>;
}

/// The members of an owned job through Windows, with the member list asked
/// by `list`.
struct Owned<'a, L> {
    job: &'a Job,
    list: L,
}
impl<L: FnMut(usize) -> Result<Listing, Error>> Members for Owned<'_, L> {
    type Pinned = OwnedHandle;
    fn list(&mut self, room: usize) -> Result<Listing, Error> {
        (self.list)(room)
    }
    fn pin(&mut self, pid: u32) -> Result<Option<OwnedHandle>, Error> {
        self.job.pin(pid)
    }
    fn end(&mut self, member: &OwnedHandle) -> Result<(), Error> {
        end_process(member)
    }
    fn wait(&mut self, member: &OwnedHandle) -> Result<(), Error> {
        // SAFETY: the pinned handle is open for the call.
        if unsafe { WaitForSingleObject(raw(member), INFINITE) } != WAIT_OBJECT_0 {
            return Err(os(
                "wait for owned process",
                std::io::Error::last_os_error(),
            ));
        }
        Ok(())
    }
}

/// End every member and wait for each one ended.
///
/// Each round asks for the whole member list. A list shorter than the count
/// in less room than the count is partial: it is asked again with room for
/// every counted member before anything is ended. A list shorter than the
/// count in room enough for it is complete: the members counted but not
/// listed are already ending by themselves, have no identifier to pin and
/// cannot be waited for, so they count as ended (T020 and T026 saw such a
/// list only after the member's exit was signaled; package S1-F1 saw it
/// with the conhost.exe of a console program that had exited).
///
/// Then the round pins every listed member it has not seen end, before it
/// ends any: ending one member can end others (one may hold the last handle
/// of a nested job that kills on close), and a member that ended that way
/// leaves the list before Windows has closed its handles (package S1-F1), so
/// it must already be pinned to be waited for. It ends the pinned members
/// through their handles and waits on each. The drain completes when every
/// listed member is one it has seen end, an empty list included.
///
/// Memory follows the members alive at once, not the members ended (ST-3):
/// the handle of a member seen ended is kept only while its identifier is
/// in the latest list, where it names that same ended process, and closed
/// once the identifier left the list; the next list has room for the count
/// of the latest one. So a tree that keeps making members while it is
/// drained holds no handle and no list room for the members already ended.
///
/// No timer, notification, scheduling wait, process-name search or message
/// retry. Contracts: Microsoft JOBOBJECT_BASIC_PROCESS_ID_LIST,
/// IsProcessInJob, TerminateProcess (asynchronous; wait on the process
/// handle), ExitProcess (handles are closed before the process is signaled).
fn drain<M: Members>(members: &mut M) -> Result<(), Error> {
    let mut ended: Vec<(u32, M::Pinned)> = Vec::new();
    let mut room = 1;
    loop {
        let listing = members.list(room)?;
        if listing.ids.len() < listing.assigned && room < listing.assigned {
            room = listing.assigned;
            continue;
        }
        room = listing.assigned.max(1);
        // An identifier no longer listed may be given to a new process once
        // its handles are closed; a later list holding it names that one.
        ended.retain(|(seen, _)| listing.ids.contains(seen));
        let mut unseen = false;
        let mut pinned = Vec::new();
        for pid in listing.ids {
            if ended.iter().any(|(seen, _)| *seen == pid) {
                continue;
            }
            unseen = true;
            // None: the member is gone, and the next list does not hold it.
            if let Some(member) = members.pin(pid)? {
                pinned.push((pid, member));
            }
        }
        if !unseen {
            return Ok(());
        }
        for (_, member) in &pinned {
            members.end(member)?;
        }
        for (pid, member) in pinned {
            members.wait(&member)?;
            ended.push((pid, member));
        }
    }
}

/// Request the end of a pinned member. TerminateProcess reports ACCESS_DENIED
/// if exit has started concurrently; kernel teardown may not yet be signaled,
/// so the caller waits for that exit without sending another termination.
fn end_process(process: &OwnedHandle) -> Result<(), Error> {
    // SAFETY: the handle was opened with PROCESS_TERMINATE and is open.
    if let Err(error) = unsafe { TerminateProcess(raw(process), 1) }
        && error.code() != ERROR_ACCESS_DENIED.to_hresult()
    {
        return Err(os("terminate owned process", error));
    }
    Ok(())
}

/// Only this owner holds the non-inheritable job. IO workers hold a weak reference only.
pub(crate) struct Owner {
    job: Option<Arc<Job>>,
}
impl Owner {
    pub(crate) fn on_exit(&self) -> impl FnOnce() -> Result<(), Error> + Send + 'static {
        let job = self.job.as_ref().map(Arc::downgrade);
        move || match job.and_then(|job| job.upgrade()) {
            Some(job) => job.terminate_and_wait(),
            None => Ok(()),
        }
    }
    pub(crate) fn termination_task(
        &self,
    ) -> Result<impl FnOnce() -> Result<(), Error> + Send + 'static, Error> {
        let job = self.job.clone().ok_or_else(|| {
            Error::new(
                ErrorKind::ForceForbidden,
                "terminate",
                "cooperative process",
            )
        })?;
        Ok(move || job.terminate_and_wait())
    }
}

/// A process snapshot of the threads of one process (Microsoft Learn,
/// PssCaptureSnapshot). It copies no memory of that process.
struct ThreadSnapshot(HPSS);
impl ThreadSnapshot {
    fn of(child: &Child) -> Result<Self, Error> {
        let mut snapshot = HPSS::default();
        // SAFETY: `child` owns the handle Windows gave its creator, which has
        // every right; the output is a snapshot handle.
        let status = unsafe {
            PssCaptureSnapshot(
                HANDLE(child.as_raw_handle()),
                PSS_CAPTURE_THREADS,
                None,
                &mut snapshot,
            )
        };
        succeeded("snapshot child threads", status)?;
        Ok(Self(snapshot))
    }
}
impl Drop for ThreadSnapshot {
    fn drop(&mut self) {
        // SAFETY: the snapshot belongs to this process and is freed once. As
        // with a closed handle, a drop has nobody to tell of a failure.
        unsafe { PssFreeSnapshot(GetCurrentProcess(), self.0) };
    }
}

/// The position of a walk through a snapshot.
struct WalkMarker(HPSSWALK);
impl WalkMarker {
    fn new() -> Result<Self, Error> {
        let mut marker = HPSSWALK::default();
        // SAFETY: no allocator asks for the default one; the output is a marker.
        let status = unsafe { PssWalkMarkerCreate(None, &mut marker) };
        succeeded("walk child threads", status)?;
        Ok(Self(marker))
    }
}
impl Drop for WalkMarker {
    fn drop(&mut self) {
        // SAFETY: the marker is this value's own and freed once (as above).
        unsafe { PssWalkMarkerFree(self.0) };
    }
}

/// The Pss functions return their error instead of setting the last one.
fn succeeded(operation: &str, status: u32) -> Result<(), Error> {
    match WIN32_ERROR(status) {
        ERROR_SUCCESS => Ok(()),
        error => Err(os(operation, windows::core::Error::from(error))),
    }
}

/// A thread of a child, as its snapshot saw it.
#[derive(Debug)]
struct ChildThread {
    id: u32,
    suspended: bool,
}

/// The entry is read through a buffer of whole u64s: aligned like the entry,
/// and every byte of it is initialized, padding included.
const THREAD_ENTRY_SLOTS: usize = size_of::<PSS_THREAD_ENTRY>() / size_of::<u64>();
const _: () = assert!(THREAD_ENTRY_SLOTS * size_of::<u64>() == size_of::<PSS_THREAD_ENTRY>());
const _: () = assert!(align_of::<PSS_THREAD_ENTRY>() <= align_of::<u64>());

/// The threads of `child` and of no other process. The cost follows that one
/// process, not the threads that run on the PC.
fn child_threads(child: &Child) -> Result<Vec<ChildThread>, Error> {
    let snapshot = ThreadSnapshot::of(child)?;
    let marker = WalkMarker::new()?;
    let mut threads = Vec::new();
    loop {
        let mut buffer = [0_u64; THREAD_ENTRY_SLOTS];
        // SAFETY: the snapshot and the marker are open; the byte slice covers
        // exactly the buffer, which is not used otherwise during the call. A
        // successful walk wrote one entry, a plain structure for which every
        // bit pattern is valid, into that aligned buffer.
        let (status, entry) = unsafe {
            let bytes = std::slice::from_raw_parts_mut(
                buffer.as_mut_ptr().cast::<u8>(),
                size_of::<PSS_THREAD_ENTRY>(),
            );
            let status = PssWalkSnapshot(snapshot.0, PSS_WALK_THREADS, marker.0, Some(bytes));
            (status, buffer.as_ptr().cast::<PSS_THREAD_ENTRY>().read())
        };
        if WIN32_ERROR(status) == ERROR_NO_MORE_ITEMS {
            return Ok(threads);
        }
        succeeded("walk child threads", status)?;
        threads.push(ChildThread {
            id: entry.ThreadId,
            suspended: entry.SuspendCount > 0,
        });
    }
}

/// Resume the thread `id` of `child`, which must be suspended.
fn resume_thread(child: &Child, id: u32) -> Result<(), Error> {
    // SAFETY: the opened handle is owned here and has the rights each call needs.
    unsafe {
        let thread = owned(
            OpenThread(
                THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
                false,
                id,
            )
            .map_err(|e| os("open child thread", e))?,
        );
        // A thread that is gone frees its identifier for a thread of any
        // process. The open handle names one thread for good, and the child's
        // own identifier stays its own while `child` holds its handle.
        match GetProcessIdOfThread(raw(&thread)) {
            0 => return Err(os("check child thread", io::Error::last_os_error())),
            owner if owner != child.id() => {
                return Err(os("check child thread", "the thread is not the child's"));
            }
            _ => {}
        }
        match ResumeThread(raw(&thread)) {
            u32::MAX => Err(os("resume child", io::Error::last_os_error())),
            0 => Err(os("resume child", "the thread was not suspended")),
            _ => Ok(()),
        }
    }
}

/// Resume the thread a child created suspended waits on. Command does not give
/// that thread's handle, so it is found among the child's own threads. A child
/// without a suspended thread did not wait: an error, not a start.
fn resume_initial_thread(child: &Child) -> Result<(), Error> {
    let waiting = child_threads(child)?
        .into_iter()
        .find(|thread| thread.suspended)
        .ok_or_else(|| os("resume child", "the child has no suspended thread"))?;
    resume_thread(child, waiting.id)
}

/// Let a child created suspended run, once `join` made it a member of its job.
/// When either fails, only this child is ended and reaped. It has not run,
/// unless another program resumed it: then it may have run even before it
/// joined, and what it started by then is no member and is not ended here.
fn start_suspended(
    child: &mut Child,
    join: impl FnOnce(&Child) -> Result<(), Error>,
) -> Result<(), Error> {
    let Err(error) = join(child).and_then(|()| resume_initial_thread(child)) else {
        return Ok(());
    };
    // Include cleanup failures instead of hiding them.
    let cleanup = child.kill().and_then(|()| child.wait().map(|_| ()));
    Err(match cleanup {
        Ok(()) => error,
        Err(e) => os("cleanup failed suspended launch", format!("{error}; {e}")),
    })
}

/// Launch once under the selected lifetime policy; no retry after a failed breakaway.
pub(crate) fn spawn(
    command: &mut Command,
    termination: Termination,
) -> Result<(Child, Owner), Error> {
    if termination == Termination::Cooperative {
        let child = command
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|e| Error::new(ErrorKind::Spawn, "spawn", e))?;
        return Ok((child, Owner { job: None }));
    }
    let mut flags = CREATE_NO_WINDOW.0 | CREATE_SUSPENDED.0;
    if termination == Termination::SafeOnEof {
        let observed = containment();
        if observed.in_job? && observed.kill_on_close? && observed.breakaway? {
            flags |= CREATE_BREAKAWAY_FROM_JOB.0;
        }
    }
    let job = Arc::new(Job::new(termination == Termination::OwnedTree)?);
    let mut child = command
        .creation_flags(flags)
        .spawn()
        .map_err(|e| Error::new(ErrorKind::Spawn, "spawn suspended", e))?;
    // The child cannot create descendants before it is a member of the job.
    start_suspended(&mut child, |child| job.assign(child))?;
    Ok((child, Owner { job: Some(job) }))
}

/// `serve_stdio` needs both standard handles of this process. Without one,
/// std would read EOF or drop every write silently; refuse instead.
pub(crate) fn check_served_stdio() -> Result<(), Error> {
    for (name, handle) in [
        ("stdin", io::stdin().as_raw_handle()),
        ("stdout", io::stdout().as_raw_handle()),
    ] {
        if no_handle(handle) {
            return Err(os(
                "serve_stdio",
                format!("this process has no {name} handle"),
            ));
        }
    }
    Ok(())
}

/// The served output: this process's stdout, through std's lock so that a
/// frame is never cut by a `print!` on another thread.
pub(crate) struct ServedOutput;
impl Write for ServedOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        io::stdout().lock().write(bytes)
    }
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut out = io::stdout().lock();
        out.write_all(bytes)?;
        out.flush()
    }
    fn flush(&mut self) -> io::Result<()> {
        io::stdout().lock().flush()
    }
}
impl Sink for ServedOutput {
    /// Close this process's stdout, so the parent reads EOF. The handle is
    /// first taken away from std: a later `print!` then finds no stdout (std
    /// writes nothing then) instead of a handle value Windows may have given
    /// to another object. A stderr that is the same handle goes with it.
    fn finish(self) -> io::Result<()> {
        let stdout = io::stdout();
        let mut out = stdout.lock();
        let flushed = out.flush();
        let handle = out.as_raw_handle();
        if no_handle(handle) {
            return flushed;
        }
        let shared = io::stderr().as_raw_handle() == handle;
        // SAFETY: the handle is this process's stdout, which the server owns;
        // std no longer names it once SetStdHandle succeeded, and the lock
        // keeps std from writing to it meanwhile.
        unsafe {
            if SetStdHandle(STD_OUTPUT_HANDLE, std::ptr::null_mut()) == 0
                || (shared && SetStdHandle(STD_ERROR_HANDLE, std::ptr::null_mut()) == 0)
            {
                return Err(io::Error::last_os_error());
            }
            drop(OwnedHandle::from_raw_handle(handle));
        }
        drop(out);
        flushed
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test setup and assertions fail loudly on purpose"
    )]
    use super::*;
    use hbs_testkit::{Limits, Role, supervise};
    use std::{cell::Cell, collections::BTreeMap, rc::Rc, time::Duration};
    use windows::Win32::Foundation::{
        DUPLICATE_HANDLE_OPTIONS, DUPLICATE_SAME_ACCESS, DuplicateHandle,
    };

    /// Microsoft Learn, Job Object Security and Access Rights: the right to
    /// query a job, without the right to assign processes to it.
    const JOB_OBJECT_QUERY: u32 = 0x0004;

    const LIMITS: Limits = Limits {
        case: Duration::from_secs(120),
        reap: Duration::from_secs(30),
    };
    fn supervised(name: &str) -> bool {
        supervise(name, LIMITS) == Role::Supervisor
    }

    /// A suspended process of this test executable, never resumed. Drop ends
    /// it, including during assertion unwind; only our own fixture process.
    struct TestChild(Child);
    impl TestChild {
        fn start() -> Self {
            let child = Command::new(std::env::current_exe().unwrap())
                .env_clear()
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .creation_flags(CREATE_NO_WINDOW.0 | CREATE_SUSPENDED.0)
                .spawn()
                .unwrap();
            Self(child)
        }
        fn handle(&self) -> HANDLE {
            HANDLE(self.0.as_raw_handle())
        }
        fn join(&self, job: &Job) -> Result<(), Error> {
            job.assign(&self.0)
        }
        /// Whether the child still waits on its initial thread, unresumed.
        fn waits(&self) -> bool {
            child_threads(&self.0).unwrap().iter().any(|t| t.suspended)
        }
        fn signaled(&self) -> bool {
            unsafe { WaitForSingleObject(self.handle(), 0) == WAIT_OBJECT_0 }
        }
    }
    impl Drop for TestChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn empty_job_finishes_without_any_completion_notification() -> Result<(), Error> {
        // F1: no completion port exists, including for repeated completion calls.
        let job = Job::new(true)?;
        job.terminate_and_wait()?;
        job.terminate_and_wait()
    }

    #[test]
    fn a_list_shorter_than_its_count_in_room_enough_completes_the_drain() -> Result<(), Error> {
        // T020 AC21 saw a successful answer that counts a member but lists
        // none. In room for fewer than the count it is partial and asked
        // again with room for all; in room enough it is complete, since the
        // counted member has no identifier to pin (decision of package S1-3,
        // as hbs_testkit). Neither an error nor a repeated question: a drain
        // that waits for the count to reach 0 asks a third time, one that
        // calls it an error fails here.
        let job = Job::new(true)?;
        let mut rooms = Vec::new();
        job.drain_members(|room| {
            rooms.push(room);
            if rooms.len() > 2 {
                return listing(Ok(()), 0, 0, &[]);
            }
            listing(Ok(()), 2, 0, &[])
        })?;
        assert_eq!(rooms, [1, 2]);
        // A completed drain completes again without asking anything.
        job.drain_members(|_| panic!("a completed drain asked the list again"))
    }

    /// A model of a tree that keeps making members while it is drained: when
    /// its last running member is ended, a new member starts, `births` times.
    /// An ended member stays in the job until the next whole list has shown
    /// it, as a member seen ended before the list drops it. Each pin counts
    /// itself while it is held.
    struct Churning {
        /// The job's members in list order; `ending` are ended but listed.
        members: Vec<u32>,
        ending: Vec<u32>,
        next: u32,
        births: usize,
        open: Rc<Cell<usize>>,
        /// The identifiers of the latest list.
        latest: Vec<u32>,
        /// (room asked, members counted) of each list.
        lists: Vec<(usize, usize)>,
        /// (pins held, members in the latest list) at each pin.
        pins: Vec<(usize, usize)>,
        ends: BTreeMap<u32, usize>,
        waits: BTreeMap<u32, usize>,
    }
    struct Pin {
        pid: u32,
        open: Rc<Cell<usize>>,
    }
    impl Drop for Pin {
        fn drop(&mut self) {
            self.open.set(self.open.get() - 1);
        }
    }
    impl Members for Churning {
        type Pinned = Pin;
        fn list(&mut self, room: usize) -> Result<Listing, Error> {
            let assigned = self.members.len();
            let ids: Vec<u32> = self.members.iter().copied().take(room).collect();
            self.lists.push((room, assigned));
            if ids.len() == assigned {
                let ending = std::mem::take(&mut self.ending);
                self.members.retain(|pid| !ending.contains(pid));
            }
            self.latest = ids.clone();
            Ok(Listing { assigned, ids })
        }
        fn pin(&mut self, pid: u32) -> Result<Option<Pin>, Error> {
            assert!(self.latest.contains(&pid), "pinned {pid}, not listed");
            self.open.set(self.open.get() + 1);
            self.pins.push((self.open.get(), self.latest.len()));
            Ok(Some(Pin {
                pid,
                open: self.open.clone(),
            }))
        }
        fn end(&mut self, member: &Pin) -> Result<(), Error> {
            *self.ends.entry(member.pid).or_default() += 1;
            if !self.ending.contains(&member.pid) {
                self.ending.push(member.pid);
            }
            let running = self.members.iter().any(|pid| !self.ending.contains(pid));
            if !running && self.births > 0 {
                self.births -= 1;
                self.members.push(self.next);
                self.next += 1;
            }
            Ok(())
        }
        fn wait(&mut self, member: &Pin) -> Result<(), Error> {
            assert!(self.ends.contains_key(&member.pid), "waited before ending");
            *self.waits.entry(member.pid).or_default() += 1;
            Ok(())
        }
    }

    #[test]
    fn a_drain_holds_handles_and_list_room_for_the_listed_members_only() -> Result<(), Error> {
        // F1 of package S1-3, ST-3: four members, then a tree that makes a
        // new member each time its last one is ended, thirty times. A drain
        // that keeps the handle of every member it ended holds 34 by the end;
        // one whose list room only grows keeps asking with room for four
        // while two are listed. A drain that closes the handle of an ended
        // member still listed takes the same, ended process for a new member
        // and ends it again.
        let open = Rc::new(Cell::new(0));
        let mut tree = Churning {
            members: vec![1, 2, 3, 4],
            ending: Vec::new(),
            next: 5,
            births: 30,
            open: open.clone(),
            latest: Vec::new(),
            lists: Vec::new(),
            pins: Vec::new(),
            ends: BTreeMap::new(),
            waits: BTreeMap::new(),
        };
        drain(&mut tree)?;
        assert!(tree.members.is_empty() && tree.births == 0);
        let once: BTreeMap<u32, usize> = (1..=34).map(|pid| (pid, 1)).collect();
        assert_eq!(tree.ends, once);
        assert_eq!(tree.waits, once);
        // Every pin was within the members of the latest list.
        for &(held, listed) in &tree.pins {
            assert!(held <= listed, "{held} pins held, {listed} listed");
        }
        assert_eq!(tree.pins.iter().map(|&(held, _)| held).max(), Some(5));
        // Every list had room for the count of the one before, no more.
        assert_eq!(tree.lists[0].0, 1);
        for pair in tree.lists.windows(2) {
            assert!(pair[1].0 <= pair[0].1.max(1), "lists {pair:?}");
        }
        // The drain returned with no handle held.
        assert_eq!(open.get(), 0);
        Ok(())
    }

    #[test]
    fn every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it()
    -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it",
        ) {
            return Ok(());
        }
        // A member that ended leaves the list before its handles are closed
        // (S1-F1), so after one round the next list can omit a member that is
        // still ending. Model it: two suspended members, the real list until
        // it holds both, then an empty answer. Both must have been pinned in
        // that round and waited for. A drain that ends one member per list,
        // or that ends members of a partial list, leaves `second` running.
        let job = Job::new(true)?;
        let (first, second) = (TestChild::start(), TestChild::start());
        first.join(&job)?;
        second.join(&job)?;
        let mut rooms = Vec::new();
        let mut whole = false;
        job.drain_members(|room| {
            rooms.push(room);
            if whole {
                return listing(Ok(()), 0, 0, &[]);
            }
            let real = job.list(room)?;
            whole = real.ids.len() == 2;
            Ok(real)
        })?;
        // The first question had room for one of two: asked again with room
        // for both before anything was ended.
        assert_eq!(rooms, [1, 2, 2]);
        assert!(first.signaled());
        assert!(second.signaled());
        Ok(())
    }

    #[test]
    fn a_member_ended_by_the_end_of_another_member_is_waited_for() -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::a_member_ended_by_the_end_of_another_member_is_waited_for",
        ) {
            return Ok(());
        }
        // `holder` keeps the only handle of a nested kill-on-close job whose
        // member is `inner` (both in the owned job), like a child that owns
        // its own tree. Ending `holder` ends `inner` too, and `inner` may
        // leave the owned job's list before it is signaled. A drain that
        // pinned one member, ended it and asked the list again could return
        // while `inner` is still ending; pinning every listed member first
        // waits for it. The real lists only: no injected answer.
        let job = Job::new(true)?;
        let (holder, inner) = (TestChild::start(), TestChild::start());
        holder.join(&job)?;
        inner.join(&job)?;
        let nested = Job::new(true)?;
        inner.join(&nested)?;
        let mut copy = HANDLE::default();
        unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                raw(&nested.handle),
                holder.handle(),
                &mut copy,
                0,
                false,
                DUPLICATE_SAME_ACCESS,
            )
        }
        .map_err(|e| os("give the nested job to its holder", e))?;
        drop(nested);
        job.terminate_and_wait()?;
        assert!(holder.signaled());
        assert!(inner.signaled());
        Ok(())
    }

    #[test]
    fn a_child_its_job_refuses_never_runs_and_is_the_only_one_ended() -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::a_child_its_job_refuses_never_runs_and_is_the_only_one_ended",
        ) {
            return Ok(());
        }
        // A handle of the job without the right to assign, so Windows itself
        // refuses the membership. Catches a child resumed before it joins (it
        // no longer waits when `join` is called), a refused child left behind
        // (not signaled), and an ended neighbour.
        let job = Job::new(false)?;
        let mut copy = HANDLE::default();
        // SAFETY: valid handles of this process; the copy is owned below.
        let refusing = unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                raw(&job.handle),
                GetCurrentProcess(),
                &mut copy,
                JOB_OBJECT_QUERY,
                false,
                DUPLICATE_HANDLE_OPTIONS(0),
            )
            .map_err(|e| os("copy the test job", e))?;
            Job {
                handle: owned(copy),
                finished: Mutex::new(false),
            }
        };
        let (mut refused, neighbour) = (TestChild::start(), TestChild::start());
        let mut waited = false;
        let error = start_suspended(&mut refused.0, |child| {
            waited = child_threads(child)?.iter().any(|t| t.suspended);
            refusing.assign(child)
        })
        .unwrap_err();
        assert_eq!(error.operation, "assign owned tree");
        assert!(waited, "the child ran before it joined its job");
        assert!(refused.signaled());
        assert!(!neighbour.signaled() && neighbour.waits());
        assert!(job.list(1)?.ids.is_empty());
        Ok(())
    }

    #[test]
    fn a_child_that_did_not_wait_to_join_its_job_is_refused_and_ended() -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::a_child_that_did_not_wait_to_join_its_job_is_refused_and_ended",
        ) {
            return Ok(());
        }
        // A launch that loses CREATE_SUSPENDED runs its child before the job
        // owns it. The start sees that nothing waited and fails, so no managed
        // launch works without the flag. The child is this test executable
        // running `reads_until_eof`: it reads its open stdin for as long as it
        // lives.
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "platform::implementation::tests::reads_until_eof",
                "--skip",
                READS_UNTIL_EOF,
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0);
        let mut running = TestChild(command.spawn().unwrap());
        // Held apart from the child: its wait would close it.
        let stdin = running.0.stdin.take();
        let job = Job::new(true)?;
        let error = start_suspended(&mut running.0, |child| job.assign(child)).unwrap_err();
        assert_eq!(error.operation, "resume child");
        assert!(running.signaled());
        drop(stdin);
        Ok(())
    }

    const READS_UNTIL_EOF: &str = "hbs_rpc child that reads until eof";
    #[test]
    fn reads_until_eof() {
        if std::env::args().any(|arg| arg == READS_UNTIL_EOF) {
            io::copy(&mut io::stdin(), &mut io::sink()).unwrap();
        }
    }

    #[test]
    fn a_thread_of_another_process_is_never_resumed() -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::a_thread_of_another_process_is_never_resumed",
        ) {
            return Ok(());
        }
        // The identifier of a listed thread that is gone can name a thread of
        // another process by the time it is opened. Model it with the other
        // process's own waiting thread. Catches a resume that trusts the
        // identifier, and a list that holds the threads of other processes.
        let (child, other) = (TestChild::start(), TestChild::start());
        let foreign = child_threads(&other.0)?;
        let own = child_threads(&child.0)?;
        assert!(own.iter().all(|t| foreign.iter().all(|f| f.id != t.id)));
        for thread in &foreign {
            let error = resume_thread(&child.0, thread.id).unwrap_err();
            assert_eq!(error.operation, "check child thread");
        }
        assert!(other.waits() && child.waits());
        Ok(())
    }

    #[test]
    fn partial_membership_and_real_query_errors_stay_distinct() -> Result<(), Error> {
        let one = listing(Err(ERROR_MORE_DATA.into()), 2, 1, &[123])?;
        assert_eq!(
            one,
            Listing {
                assigned: 2,
                ids: vec![123]
            }
        );
        // The returned PID must still be drained even if the other count changed.
        assert_eq!(
            listing(Ok(()), 0, 1, &[123])?,
            Listing {
                assigned: 0,
                ids: vec![123]
            }
        );
        assert_eq!(
            listing(Err(ERROR_ACCESS_DENIED.into()), 2, 1, &[123])
                .unwrap_err()
                .kind,
            ErrorKind::OperatingSystem
        );
        assert_eq!(
            listing(Err(ERROR_MORE_DATA.into()), 2, 0, &[0])
                .unwrap_err()
                .kind,
            ErrorKind::OperatingSystem
        );
        // More identifiers claimed than the buffer has room for.
        assert_eq!(
            listing(Ok(()), 2, 2, &[123]).unwrap_err().kind,
            ErrorKind::OperatingSystem
        );
        Ok(())
    }
}
