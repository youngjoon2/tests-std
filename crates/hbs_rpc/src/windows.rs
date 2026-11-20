//! Windows lifecycle only. No process-name search or window inspection.
use crate::{Error, ErrorKind, Termination, rpc::Sink};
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
        ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
    },
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
        },
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_BASIC_PROCESS_ID_LIST,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicProcessIdList,
            JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        },
        Threading::{
            CREATE_NO_WINDOW, CREATE_SUSPENDED, INFINITE, OpenProcess, OpenThread,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            ResumeThread, THREAD_SUSPEND_RESUME, TerminateProcess, WaitForSingleObject,
        },
    },
};

// The windows crate gives SetStdHandle only with a feature this crate does not
// enable (Win32_System_Console). Microsoft Learn, SetStdHandle and GetStdHandle:
// STD_OUTPUT_HANDLE is (DWORD)-11, STD_ERROR_HANDLE is (DWORD)-12.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetStdHandle(std_handle: u32, handle: *mut c_void) -> i32;
}
const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
const STD_ERROR_HANDLE: u32 = -12_i32 as u32;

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
    fn new() -> Result<Self, Error> {
        // SAFETY: unnamed non-inheritable handles; structures match the bindings.
        unsafe {
            let handle = owned(CreateJobObjectW(None, None).map_err(|e| os("create job", e))?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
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
    fn terminate_and_wait(&self) -> Result<(), Error> {
        self.drain_members(|room| self.list(room))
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
    /// End every member of the owned tree and wait for each one ended.
    ///
    /// Each round asks for the whole member list (asking again with more
    /// room before anything is ended when the list was partial) and pins
    /// every listed member it has not seen end, before it ends any: ending
    /// one member can end others (one may hold the last handle of a nested
    /// job that kills on close), and a member that ended that way leaves the
    /// list before Windows has closed its handles (package S1-F1). Then it ends
    /// the pinned members through their handles and waits on each. Only a
    /// successful (0 counted, 0 listed) answer completes the drain. A round
    /// with nothing to pin (members counted but not listed, or listed members
    /// all seen ended) is `Changing`: a scheduling opportunity, then the list
    /// again. The handles of members seen ended stay open until the drain
    /// returns, so a listed identifier equal to one of them names that same
    /// process. No timer, notification, process-name search or message retry.
    /// Contracts: Microsoft JOBOBJECT_BASIC_PROCESS_ID_LIST, IsProcessInJob,
    /// TerminateProcess (asynchronous; wait on the process handle), ExitProcess
    /// (handles are closed before the process is signaled).
    fn drain_members(
        &self,
        mut list: impl FnMut(usize) -> Result<Listing, Error>,
    ) -> Result<(), Error> {
        let mut finished = crate::queue::lock(&self.finished);
        if *finished {
            return Ok(());
        }
        let mut ended: Vec<(u32, OwnedHandle)> = Vec::new();
        let mut room = 1;
        loop {
            let listing = list(room)?;
            if listing.ids.len() < listing.assigned && room < listing.assigned {
                room = listing.assigned;
                continue;
            }
            if listing.assigned == 0 && listing.ids.is_empty() {
                *finished = true;
                return Ok(());
            }
            let mut pinned = Vec::new();
            for pid in listing.ids {
                if ended.iter().any(|(seen, _)| *seen == pid) {
                    continue;
                }
                if let Some(process) = self.pin(pid)? {
                    pinned.push((pid, process));
                }
            }
            if pinned.is_empty() {
                // An active cleanup race, not an idle/periodic poll. Yield a
                // scheduling opportunity to kernel teardown; no duration,
                // deadline, sleep or notification wait.
                std::thread::yield_now();
                continue;
            }
            for (_, process) in &pinned {
                end_process(process)?;
            }
            for (pid, process) in pinned {
                // SAFETY: the pinned handle is open for the call.
                if unsafe { WaitForSingleObject(raw(&process), INFINITE) } != WAIT_OBJECT_0 {
                    return Err(os(
                        "wait for owned process",
                        std::io::Error::last_os_error(),
                    ));
                }
                ended.push((pid, process));
            }
        }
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

/// Only this owner holds the non-inheritable kill-on-close job. IO workers do not.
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

fn resume_initial_thread(pid: u32) -> Result<(), Error> {
    // Command does not expose the initial thread handle. Snapshot thread IDs,
    // select only the still-suspended child PID, and open that one thread.
    // This never enumerates processes or windows, nor looks up executable names.
    unsafe {
        let snapshot = owned(
            CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
                .map_err(|e| os("snapshot child thread", e))?,
        );
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        Thread32First(raw(&snapshot), &mut entry).map_err(|e| os("read child thread", e))?;
        loop {
            if entry.th32OwnerProcessID == pid {
                let thread = owned(
                    OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID)
                        .map_err(|e| os("open child thread", e))?,
                );
                if ResumeThread(raw(&thread)) == u32::MAX {
                    return Err(os("resume child", std::io::Error::last_os_error()));
                }
                return Ok(());
            }
            Thread32Next(raw(&snapshot), &mut entry).map_err(|e| os("find child thread", e))?;
        }
    }
}

pub(crate) fn spawn(command: &mut Command, policy: Termination) -> Result<(Child, Owner), Error> {
    if policy == Termination::Cooperative {
        let child = command
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|e| Error::new(ErrorKind::Spawn, "spawn", e))?;
        return Ok((child, Owner { job: None }));
    }
    let job = Arc::new(Job::new()?);
    let mut child = command
        .creation_flags(CREATE_NO_WINDOW.0 | CREATE_SUSPENDED.0)
        .spawn()
        .map_err(|e| Error::new(ErrorKind::Spawn, "spawn suspended", e))?;
    // SAFETY: child cannot create descendants before it is assigned to the job.
    let start =
        unsafe { AssignProcessToJobObject(raw(&job.handle), HANDLE(child.as_raw_handle())) }
            .map_err(|e| os("assign owned tree", e))
            .and_then(|()| resume_initial_thread(child.id()));
    if let Err(error) = start {
        // This branch is reachable only for OwnedTree, and this PID has never
        // executed user code. Include cleanup failures instead of hiding them.
        let cleanup = child.kill().and_then(|()| child.wait().map(|_| ()));
        return Err(match cleanup {
            Ok(()) => error,
            Err(e) => os("cleanup failed suspended launch", format!("{error}; {e}")),
        });
    }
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
    #![allow(clippy::unwrap_used)]
    use super::*;
    use hbs_testkit::{Limits, Role, supervise};
    use std::time::Duration;
    use windows::Win32::{
        Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle},
        System::Threading::GetCurrentProcess,
    };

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
            unsafe { AssignProcessToJobObject(raw(&job.handle), self.handle()) }
                .map_err(|e| os("assign test member", e))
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
        let job = Job::new()?;
        job.terminate_and_wait()?;
        job.terminate_and_wait()
    }

    #[test]
    fn changing_membership_is_neither_an_error_nor_completion() -> Result<(), Error> {
        if supervised(
            "platform::implementation::tests::changing_membership_is_neither_an_error_nor_completion",
        ) {
            return Ok(());
        }
        // T020 AC21: inject the exact successful (assigned=1, returned=0)
        // snapshot observed during natural exit, then drain a real owned member.
        // Returning success early leaves the suspended process alive; returning
        // the old "missing process identifier" error fails the test immediately.
        let job = Job::new()?;
        let child = TestChild::start();
        child.join(&job)?;
        let mut changing = 3;
        job.drain_members(|room| {
            if changing > 0 {
                changing -= 1;
                listing(Ok(()), 1, 0, &[])
            } else {
                job.list(room)
            }
        })?;
        assert_eq!(changing, 0);
        assert!(child.signaled());
        assert_eq!(
            job.list(1)?,
            Listing {
                assigned: 0,
                ids: Vec::new()
            }
        );
        // Idempotent completion still needs no completion port or timer.
        job.terminate_and_wait()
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
        let job = Job::new()?;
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
        let job = Job::new()?;
        let (holder, inner) = (TestChild::start(), TestChild::start());
        holder.join(&job)?;
        inner.join(&job)?;
        let nested = Job::new()?;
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
