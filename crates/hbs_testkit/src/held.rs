//! A member of another process's job that cannot finish ending until the test releases it
//! (package SIM-REAP).
//!
//! What is left of a program's job after the program itself exited (a console host, a
//! descendant) ends when Windows gets to it. A test that needs such a member to outlast a limit
//! holds one of its own instead of slowing the PC down:
//!
//! - The member is created as a child of the program, by `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS`:
//!   it joins the job of that parent (Microsoft Learn, `UpdateProcThreadAttribute`), inherits no
//!   handle and gets no window.
//! - It is created as the debuggee of the test's thread (`DEBUG_ONLY_THIS_PROCESS`). Its first
//!   thread reports its creation to the debugger and waits for it before its first instruction
//!   (Microsoft Learn, "Debugging Events"), and nobody answers here: it never runs a program, and
//!   a `TerminateProcess` does not signal it until the debugger lets it go.
//!
//! It touches no process but the one it created. The parent is opened only to be named.

use crate::{job, supervisor};
use std::{
    ffi::c_void,
    io,
    marker::PhantomData,
    mem::size_of,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    ptr,
    time::{Duration, Instant},
};

type Handle = *mut c_void;

/// How long a released member may take to be seen ended. It only bounds a broken case.
const RELEASE_LIMIT: Duration = Duration::from_secs(30);

const PROCESS_CREATE_PROCESS: u32 = 0x0000_0080;
const DEBUG_ONLY_THIS_PROCESS: u32 = 0x0000_0002;
const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
const PROC_THREAD_ATTRIBUTE_PARENT_PROCESS: usize = 0x0002_0000;

/// `STARTUPINFOEXW`: only its size and the attribute list are given.
#[repr(C)]
struct StartupInfo {
    size: u32,
    names: [usize; 3],
    numbers: [u32; 8],
    shorts: [u16; 2],
    handles: [usize; 4],
    attributes: *mut c_void,
}
const _: () = assert!(size_of::<StartupInfo>() == 112);

/// `PROCESS_INFORMATION`.
#[repr(C)]
struct ProcessInformation {
    process: Handle,
    thread: Handle,
    process_id: u32,
    thread_id: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, process_id: u32) -> Handle;
    fn InitializeProcThreadAttributeList(
        list: *mut c_void,
        count: u32,
        flags: u32,
        size: *mut usize,
    ) -> i32;
    fn UpdateProcThreadAttribute(
        list: *mut c_void,
        flags: u32,
        attribute: usize,
        value: *const c_void,
        size: usize,
        previous: *mut c_void,
        returned: *mut usize,
    ) -> i32;
    fn DeleteProcThreadAttributeList(list: *mut c_void);
    fn CreateProcessW(
        application: *const u16,
        command_line: *mut u16,
        process_attributes: *const c_void,
        thread_attributes: *const c_void,
        inherit: i32,
        flags: u32,
        environment: *const c_void,
        directory: *const u16,
        startup: *const StartupInfo,
        information: *mut ProcessInformation,
    ) -> i32;
    fn DebugActiveProcessStop(process_id: u32) -> i32;
}

/// A held member ([`hold_member`]). Released, or dropped, it ends.
#[derive(Debug)]
pub struct HeldMember {
    pid: u32,
    process: OwnedHandle,
    held: bool,
    /// Windows lets only the thread that created the member let it go.
    _thread: PhantomData<*const ()>,
}

/// Adds a member to the job of the running process `root` and holds it: it runs no code, and
/// once something ends it, it is not seen ended until [`HeldMember::release`]. Call it in a
/// supervised worker, before `root` exits. Every failure is a panic.
pub fn hold_member(root: u32) -> HeldMember {
    if !supervisor::in_worker() {
        panic!(
            "hold_member({root}) was called outside a supervised worker; call supervise first in the test"
        );
    }
    create(root).unwrap_or_else(|error| panic!("hold_member({root}): {error}"))
}

/// The attribute list of one start, and its storage.
struct Attributes(Vec<usize>);

impl Attributes {
    fn new() -> io::Result<Attributes> {
        let mut size = 0;
        // SAFETY: a null list asks for the size; it fails by contract and is not looked at.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut size) };
        let mut list = vec![0_usize; size.div_ceil(size_of::<usize>())];
        // SAFETY: the storage has the size Windows asked for and outlives the list.
        if unsafe { InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), 1, 0, &mut size) }
            == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Attributes(list))
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: the list was initialized and is deleted once, before its storage.
        unsafe { DeleteProcThreadAttributeList(self.0.as_mut_ptr().cast()) };
    }
}

fn create(root: u32) -> io::Result<HeldMember> {
    // Any program file will do: no instruction of it runs.
    let program: Vec<u16> = std::env::current_exe()?
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: every pointer names a live value of the documented layout for its call; the
    // handles Windows returns are new and owned from there.
    unsafe {
        let parent = OpenProcess(PROCESS_CREATE_PROCESS, 0, root);
        if parent.is_null() {
            return Err(io::Error::last_os_error());
        }
        let parent = OwnedHandle::from_raw_handle(parent);
        let parent_value: Handle = parent.as_raw_handle();
        let mut attributes = Attributes::new()?;
        if UpdateProcThreadAttribute(
            attributes.0.as_mut_ptr().cast(),
            0,
            PROC_THREAD_ATTRIBUTE_PARENT_PROCESS,
            (&raw const parent_value).cast(),
            size_of::<Handle>(),
            ptr::null_mut(),
            ptr::null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let startup = StartupInfo {
            size: size_of::<StartupInfo>() as u32,
            names: [0; 3],
            numbers: [0; 8],
            shorts: [0; 2],
            handles: [0; 4],
            attributes: attributes.0.as_mut_ptr().cast(),
        };
        let mut information = ProcessInformation {
            process: ptr::null_mut(),
            thread: ptr::null_mut(),
            process_id: 0,
            thread_id: 0,
        };
        if CreateProcessW(
            program.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            0,
            DEBUG_ONLY_THIS_PROCESS | EXTENDED_STARTUPINFO_PRESENT | job::CREATE_NO_WINDOW,
            ptr::null(),
            ptr::null(),
            &startup,
            &mut information,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        drop(OwnedHandle::from_raw_handle(information.thread));
        Ok(HeldMember {
            pid: information.process_id,
            process: OwnedHandle::from_raw_handle(information.process),
            held: true,
            _thread: PhantomData,
        })
    }
}

impl HeldMember {
    /// Lets the member end and returns once it is seen ended.
    pub fn release(mut self) {
        self.let_go()
            .unwrap_or_else(|error| panic!("releasing the held member {}: {error}", self.pid));
        match self.ended_by(RELEASE_LIMIT) {
            Ok(true) => {}
            Ok(false) => panic!(
                "the released member {} was not seen ended in {RELEASE_LIMIT:?}",
                self.pid
            ),
            Err(error) => panic!("waiting for the released member {}: {error}", self.pid),
        }
    }

    /// Whether the member is seen ended within `limit`.
    fn ended_by(&self, limit: Duration) -> io::Result<bool> {
        job::wait_process(
            self.process.as_raw_handle(),
            job::deadline_after(Instant::now(), limit),
        )
    }

    /// Ended first, so that it runs nothing once its debugger is gone.
    fn let_go(&mut self) -> io::Result<()> {
        if !std::mem::take(&mut self.held) {
            return Ok(());
        }
        job::end_root(self.process.as_raw_handle())
            .map_err(|error| io::Error::other(error.to_string()))?;
        // SAFETY: no pointers; this thread created the debuggee `pid`, whose handle is held.
        if unsafe { DebugActiveProcessStop(self.pid) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for HeldMember {
    fn drop(&mut self) {
        // A drop has nobody to tell of a failure; the worker's job ends what is left.
        let _ = self.let_go();
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test setup and assertions fail loudly on purpose"
    )]
    use super::*;
    use crate::{Limits, Role, supervise};

    const LIMITS: Limits = Limits {
        case: Duration::from_secs(60),
        reap: Duration::from_secs(20),
    };

    /// The member is asked to end and is not seen ended until it is released; released, or
    /// dropped, it is. The wait that must not end is a real one: it can only miss a slip on a
    /// slow PC, never fail there. The slips: a member whose end nothing holds (the debugger not
    /// asked for), one that outlives its release or its drop.
    #[test]
    fn a_held_member_ends_only_once_it_is_released_or_dropped() {
        if supervise(
            "held::tests::a_held_member_ends_only_once_it_is_released_or_dropped",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        for drop_it in [false, true] {
            let member = hold_member(std::process::id());
            let process = member.process.try_clone().unwrap();
            let ended = |limit| {
                job::wait_process(
                    process.as_raw_handle(),
                    job::deadline_after(Instant::now(), limit),
                )
                .unwrap()
            };
            assert!(!ended(Duration::ZERO));
            job::end_root(process.as_raw_handle()).unwrap();
            assert!(!ended(Duration::from_millis(300)), "its end was not held");
            if drop_it {
                drop(member);
            } else {
                member.release();
                assert!(ended(Duration::ZERO), "release returned before its end");
            }
            assert!(ended(RELEASE_LIMIT));
        }
    }

    #[test]
    fn outside_a_worker_it_refuses_to_start_anything() {
        let refused = std::panic::catch_unwind(|| hold_member(std::process::id())).unwrap_err();
        let text = refused.downcast_ref::<String>().unwrap();
        assert!(text.contains("outside a supervised worker"), "{text}");
    }
}
