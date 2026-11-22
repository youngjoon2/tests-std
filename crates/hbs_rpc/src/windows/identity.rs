//! Contract 31 observations use handles, never process names or a process list.

use super::{os, owned, raw};
use crate::{Containment, Error, ProcessStamp, Recorded};
use std::{mem::size_of, os::windows::io::AsRawHandle, process::Child};
use windows::Win32::{
    Foundation::{ERROR_INVALID_PARAMETER, FILETIME, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        JobObjects::{
            IsProcessInJob, JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, QueryInformationJobObject,
        },
        Threading::{
            GetCurrentProcess, GetCurrentProcessId, GetProcessTimes, INFINITE, OpenProcess,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            TerminateProcess, WaitForSingleObject,
        },
    },
};

pub(crate) fn containment() -> Containment {
    let observed = || -> Result<bool, Error> {
        let mut in_job = windows::core::BOOL(0);
        // SAFETY: a live pseudo-handle and a binding-sized output value.
        unsafe { IsProcessInJob(GetCurrentProcess(), None, &mut in_job) }
            .map_err(|error| os("check containing job", error))?;
        Ok(in_job.as_bool())
    };
    let in_job = observed();
    let limits = match &in_job {
        Err(error) => Err(error.clone()),
        Ok(false) => Ok((false, false)),
        Ok(true) => job_limits(),
    };
    Containment {
        in_job,
        kill_on_close: limits.as_ref().map(|value| value.0).map_err(Clone::clone),
        breakaway: limits.map(|value| value.1),
    }
}

fn job_limits() -> Result<(bool, bool), Error> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    // SAFETY: NULL names the immediate job of this process; output buffer and length match.
    unsafe {
        QueryInformationJobObject(
            None,
            JobObjectExtendedLimitInformation,
            (&mut limits as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            None,
        )
    }
    .map_err(|error| os("query containing job limits", error))?;
    let flags = limits.BasicLimitInformation.LimitFlags;
    Ok((
        flags.contains(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE),
        flags.contains(JOB_OBJECT_LIMIT_BREAKAWAY_OK)
            || flags.contains(JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK),
    ))
}

fn stamp(handle: HANDLE, pid: u32) -> Result<ProcessStamp, Error> {
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: callers keep the handle open with query rights; each output is a FILETIME.
    unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) }
        .map_err(|error| os("read process creation time", error))?;
    Ok(ProcessStamp {
        pid,
        created: (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime),
    })
}

pub(crate) fn own_stamp() -> Result<ProcessStamp, Error> {
    // SAFETY: the pseudo-handle is borrowed and never closed.
    unsafe { stamp(GetCurrentProcess(), GetCurrentProcessId()) }
}

pub(crate) fn child_stamp(child: &Child) -> Result<ProcessStamp, Error> {
    stamp(HANDLE(child.as_raw_handle()), child.id())
}

pub(crate) fn end_recorded(expected: ProcessStamp) -> Result<Recorded, Error> {
    // SAFETY: the successful open is uniquely owned and retained through check/end/wait.
    let process = unsafe {
        match OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
            false,
            expected.pid,
        ) {
            Ok(handle) => owned(handle),
            Err(error) if error.code() == ERROR_INVALID_PARAMETER.to_hresult() => {
                return Ok(Recorded::Gone);
            }
            Err(error) => return Err(os("open recorded process", error)),
        }
    };
    if stamp(raw(&process), expected.pid)? != expected {
        return Ok(Recorded::NotThatProcess);
    }
    // SAFETY: this handle has SYNCHRONIZE rights and remains open throughout the call.
    match unsafe { WaitForSingleObject(raw(&process), 0) } {
        WAIT_OBJECT_0 => return Ok(Recorded::Gone),
        WAIT_TIMEOUT => {}
        _ => {
            return Err(os(
                "check recorded process exit",
                std::io::Error::last_os_error(),
            ));
        }
    }
    // SAFETY: the same checked handle has termination rights; no PID is looked up again.
    unsafe { TerminateProcess(raw(&process), 1) }
        .map_err(|error| os("end recorded process", error))?;
    // SAFETY: the handle remains open; completion is the kernel's process exit event.
    if unsafe { WaitForSingleObject(raw(&process), INFINITE) } != WAIT_OBJECT_0 {
        return Err(os(
            "wait for recorded process",
            std::io::Error::last_os_error(),
        ));
    }
    Ok(Recorded::Ended)
}

pub(crate) fn recorded_life(expected: ProcessStamp) -> Result<crate::RecordedLife, Error> {
    use crate::RecordedLife;
    // SAFETY: the read-only query handle is uniquely owned until the last observation.
    let process = unsafe {
        match OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            false,
            expected.pid,
        ) {
            Ok(handle) => owned(handle),
            Err(error) if error.code() == ERROR_INVALID_PARAMETER.to_hresult() => {
                return Ok(RecordedLife::Gone);
            }
            Err(error) => return Err(os("observe recorded process", error)),
        }
    };
    if stamp(raw(&process), expected.pid)? != expected {
        return Ok(RecordedLife::NotThatProcess);
    }
    // SAFETY: SYNCHRONIZE rights, no waiting, same handle that supplied the creation marker.
    match unsafe { WaitForSingleObject(raw(&process), 0) } {
        WAIT_OBJECT_0 => Ok(RecordedLife::Gone),
        WAIT_TIMEOUT => Ok(RecordedLife::Alive),
        _ => Err(os(
            "observe recorded process exit",
            std::io::Error::last_os_error(),
        )),
    }
}
