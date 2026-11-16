//! Windows lifecycle only. No process-name search or window inspection.
use crate::{Error, ErrorKind, Termination};
use std::{
    mem::size_of,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    process::{Child, Command},
    sync::{Arc, Mutex},
};
use windows::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, HANDLE, WAIT_OBJECT_0,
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

struct Job {
    handle: OwnedHandle,
    finished: Mutex<bool>,
}

#[derive(Debug, Eq, PartialEq)]
enum MemberSnapshot {
    Empty,
    Changing,
    Process(u32),
}

fn member_snapshot(
    query: windows::core::Result<()>,
    list: &JOBOBJECT_BASIC_PROCESS_ID_LIST,
) -> Result<MemberSnapshot, Error> {
    if let Err(error) = query
        && (error.code() != ERROR_MORE_DATA.to_hresult() || list.NumberOfProcessIdsInList != 1)
    {
        return Err(os("query owned tree", error));
    }
    match list.NumberOfProcessIdsInList {
        0 if list.NumberOfAssignedProcesses == 0 => Ok(MemberSnapshot::Empty),
        // The count and returned IDs are not an atomic liveness test. Observed
        // on natural exit: success, assigned=1, returned=0, process signaled.
        // Neither invent an OS error nor claim the job is already empty.
        0 => Ok(MemberSnapshot::Changing),
        1 => u32::try_from(list.ProcessIdList[0])
            .map(MemberSnapshot::Process)
            .map_err(|e| os("owned process identifier", e)),
        _ => Err(os("query owned tree", "invalid returned identifier count")),
    }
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
        self.drain_members(|| self.next_member())
    }
    fn next_member(&self) -> Result<MemberSnapshot, Error> {
        // A single PID slot bounds memory independently of tree size. A partial
        // list is enough; a successful, inconsistent count is not an empty job.
        let mut list = JOBOBJECT_BASIC_PROCESS_ID_LIST::default();
        let query = unsafe {
            QueryInformationJobObject(
                Some(raw(&self.handle)),
                JobObjectBasicProcessIdList,
                &mut list as *mut _ as _,
                size_of::<JOBOBJECT_BASIC_PROCESS_ID_LIST>() as u32,
                None,
            )
        };
        member_snapshot(query, &list)
    }
    fn drain_members(
        &self,
        mut next: impl FnMut() -> Result<MemberSnapshot, Error>,
    ) -> Result<(), Error> {
        let mut finished = crate::queue::lock(&self.finished);
        if *finished {
            return Ok(());
        }
        // Drain only our job, one pinned process handle at a time. Job completion
        // notifications are not guaranteed. TerminateJobObject followed by a PID
        // query also cannot pin members already removed during termination.
        // Instead, pin membership before terminating each process and wait on its
        // kernel handle. Re-query after exit to include descendants created in the
        // meantime. No timer, notification, process-name search or message retry.
        // Contracts: Microsoft JOBOBJECT_BASIC_PROCESS_ID_LIST, IsProcessInJob,
        // TerminateProcess (asynchronous; wait on the process handle).
        // SAFETY: owned job/process handles and binding-sized buffers stay alive.
        unsafe {
            loop {
                let pid = match next()? {
                    MemberSnapshot::Empty => {
                        *finished = true;
                        return Ok(());
                    }
                    MemberSnapshot::Changing => {
                        // An active cleanup race, not an idle/periodic poll.
                        // Yield a scheduling opportunity to kernel teardown;
                        // no duration, deadline, sleep or notification wait.
                        std::thread::yield_now();
                        continue;
                    }
                    MemberSnapshot::Process(pid) => pid,
                };
                let process = match OpenProcess(
                    PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                    false,
                    pid,
                ) {
                    Ok(handle) => owned(handle),
                    // The member exited between the query and OpenProcess.
                    Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => continue,
                    Err(e) => return Err(os("open owned process", e)),
                };
                let mut member = windows::core::BOOL(0);
                IsProcessInJob(raw(&process), Some(raw(&self.handle)), &mut member)
                    .map_err(|e| os("check owned process", e))?;
                if !member.as_bool() {
                    // The queried PID was recycled. Never terminate or wait on it.
                    continue;
                }
                if let Err(error) = TerminateProcess(raw(&process), 1)
                    && error.code() != ERROR_ACCESS_DENIED.to_hresult()
                {
                    return Err(os("terminate owned process", error));
                }
                // OpenProcess already granted PROCESS_TERMINATE on this pinned
                // handle. TerminateProcess reports ACCESS_DENIED if exit has
                // started concurrently; kernel teardown may not yet be signaled.
                // Wait for that exit, without sending another termination.
                if WaitForSingleObject(raw(&process), INFINITE) != WAIT_OBJECT_0 {
                    return Err(os(
                        "wait for owned process",
                        std::io::Error::last_os_error(),
                    ));
                }
            }
        }
    }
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn empty_job_finishes_without_any_completion_notification() -> Result<(), Error> {
        // F1: no completion port exists, including for repeated completion calls.
        let job = Job::new()?;
        job.terminate_and_wait()?;
        job.terminate_and_wait()
    }

    #[test]
    fn changing_membership_is_neither_an_error_nor_completion() -> Result<(), Error> {
        // T020 AC21: inject the exact successful (assigned=1, returned=0)
        // snapshot observed during natural exit, then drain a real owned member.
        // Returning success early leaves the suspended process alive; returning
        // the old "missing process identifier" error fails the test immediately.
        struct TestChild(Child);
        impl Drop for TestChild {
            fn drop(&mut self) {
                // Only our suspended fixture process, including assertion unwind.
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let job = Job::new()?;
        let child = Command::new(std::env::current_exe().unwrap())
            .env_clear()
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0 | CREATE_SUSPENDED.0)
            .spawn()
            .unwrap();
        let child = TestChild(child);
        unsafe { AssignProcessToJobObject(raw(&job.handle), HANDLE(child.0.as_raw_handle())) }
            .map_err(|e| os("assign test member", e))?;
        let mut changing = 3;
        job.drain_members(|| {
            if changing > 0 {
                changing -= 1;
                member_snapshot(
                    Ok(()),
                    &JOBOBJECT_BASIC_PROCESS_ID_LIST {
                        NumberOfAssignedProcesses: 1,
                        ..Default::default()
                    },
                )
            } else {
                job.next_member()
            }
        })?;
        assert_eq!(changing, 0);
        assert_eq!(
            unsafe { WaitForSingleObject(HANDLE(child.0.as_raw_handle()), 0) },
            WAIT_OBJECT_0
        );
        assert_eq!(job.next_member()?, MemberSnapshot::Empty);
        // Idempotent completion still needs no completion port or timer.
        job.terminate_and_wait()
    }

    #[test]
    fn partial_membership_and_real_query_errors_stay_distinct() -> Result<(), Error> {
        let list = JOBOBJECT_BASIC_PROCESS_ID_LIST {
            NumberOfAssignedProcesses: 2,
            NumberOfProcessIdsInList: 1,
            ProcessIdList: [123],
        };
        assert_eq!(
            member_snapshot(Err(ERROR_MORE_DATA.into()), &list)?,
            MemberSnapshot::Process(123)
        );
        // The returned PID must still be drained even if the other count changed.
        assert_eq!(
            member_snapshot(
                Ok(()),
                &JOBOBJECT_BASIC_PROCESS_ID_LIST {
                    NumberOfAssignedProcesses: 0,
                    ..list
                }
            )?,
            MemberSnapshot::Process(123)
        );
        assert_eq!(
            member_snapshot(Err(ERROR_ACCESS_DENIED.into()), &list)
                .unwrap_err()
                .kind,
            ErrorKind::OperatingSystem
        );
        assert_eq!(
            member_snapshot(
                Err(ERROR_MORE_DATA.into()),
                &JOBOBJECT_BASIC_PROCESS_ID_LIST::default()
            )
            .unwrap_err()
            .kind,
            ErrorKind::OperatingSystem
        );
        Ok(())
    }
}
