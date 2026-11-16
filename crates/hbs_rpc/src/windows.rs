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
    Foundation::{HANDLE, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
        },
        IO::{CreateIoCompletionPort, GetQueuedCompletionStatus},
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_ASSOCIATE_COMPLETION_PORT, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectAssociateCompletionPortInformation, JobObjectExtendedLimitInformation,
            SetInformationJobObject, TerminateJobObject,
        },
        Threading::{
            CREATE_NO_WINDOW, CREATE_SUSPENDED, INFINITE, OpenThread, ResumeThread,
            THREAD_SUSPEND_RESUME,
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
    completion: OwnedHandle,
    finished: Mutex<bool>,
}

impl Job {
    fn new() -> Result<Self, Error> {
        // SAFETY: unnamed non-inheritable handles; structures match the bindings.
        unsafe {
            let handle = owned(CreateJobObjectW(None, None).map_err(|e| os("create job", e))?);
            let completion = owned(
                CreateIoCompletionPort(INVALID_HANDLE_VALUE, None, 0, 1)
                    .map_err(|e| os("create job completion port", e))?,
            );
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                raw(&handle),
                JobObjectExtendedLimitInformation,
                &limits as *const _ as _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .map_err(|e| os("set job limits", e))?;
            let port = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
                CompletionKey: 1usize as _,
                CompletionPort: raw(&completion),
            };
            SetInformationJobObject(
                raw(&handle),
                JobObjectAssociateCompletionPortInformation,
                &port as *const _ as _,
                size_of::<JOBOBJECT_ASSOCIATE_COMPLETION_PORT>() as u32,
            )
            .map_err(|e| os("associate completion port", e))?;
            Ok(Self {
                handle,
                completion,
                finished: Mutex::new(false),
            })
        }
    }
    fn terminate_and_wait(&self) -> Result<(), Error> {
        let mut finished = crate::queue::lock(&self.finished);
        if *finished {
            return Ok(());
        }
        // SAFETY: owned job/port stay alive throughout. Called once by the
        // explicit termination / root-exit paths, never for cooperative children.
        unsafe {
            TerminateJobObject(raw(&self.handle), 1).map_err(|e| os("terminate owned tree", e))?;
            loop {
                let mut message = 0;
                let mut key = 0;
                let mut overlapped = std::ptr::null_mut();
                GetQueuedCompletionStatus(
                    raw(&self.completion),
                    &mut message,
                    &mut key,
                    &mut overlapped,
                    INFINITE,
                )
                .map_err(|e| os("wait for owned tree", e))?;
                // JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO, documented Job completion
                // notification value; no timer, process enumeration or polling.
                if key == 1 && message == 4 {
                    *finished = true;
                    return Ok(());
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
