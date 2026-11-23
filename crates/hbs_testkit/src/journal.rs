//! Waits for an append-only fixture journal without sampling the file on a timer.

use crate::job;
use std::{
    ffi::c_void,
    fs, io,
    os::windows::ffi::OsStrExt,
    path::Path,
    time::{Duration, Instant},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn FindFirstChangeNotificationW(path: *const u16, subtree: i32, filter: u32) -> *mut c_void;
    fn FindNextChangeNotification(handle: *mut c_void) -> i32;
    fn FindCloseChangeNotification(handle: *mut c_void) -> i32;
}

struct Changes(*mut c_void);

impl Drop for Changes {
    fn drop(&mut self) {
        // SAFETY: the successful FindFirstChangeNotificationW handle is closed exactly once.
        unsafe { FindCloseChangeNotification(self.0) };
    }
}

/// Observes a complete LF-terminated matching line in a small, fresh fixture journal.
/// Arms before the first read and rearms before each subsequent read, so an append
/// between inspection and the wait cannot go unnoticed. An append from a still-open
/// Windows writer must flush file data and metadata (File::sync_all) to publish the
/// size/last-write notification.
pub fn wait_for_journal_line(
    path: &Path,
    limit: Duration,
    matches: impl Fn(&str) -> bool,
) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "journal has no parent"))?;
    let path_wide = parent
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let deadline = job::deadline_after(Instant::now(), limit);
    // SAFETY: a terminated Windows directory path lives for the call. Non-recursive
    // FILE_NAME | SIZE | LAST_WRITE observes both creation and subsequent writes.
    let raw = unsafe { FindFirstChangeNotificationW(path_wide.as_ptr(), 0, 0x01 | 0x08 | 0x10) };
    if raw as isize == -1 {
        return Err(io::Error::last_os_error());
    }
    let changes = Changes(raw);
    loop {
        match fs::read(path) {
            Ok(bytes) => {
                for line in bytes.split_inclusive(|byte| *byte == b'\n') {
                    if let Some(line) = line.strip_suffix(b"\n") {
                        let text = std::str::from_utf8(line)
                            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                        if matches(text) {
                            return Ok(());
                        }
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        if Instant::now() >= deadline || !job::wait_process(changes.0, deadline)? {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("no matching complete line in {}", path.display()),
            ));
        }
        // SAFETY: the change handle is valid and was signalled by the waited event.
        if unsafe { FindNextChangeNotification(changes.0) } == 0 {
            return Err(io::Error::last_os_error());
        }
    }
}
