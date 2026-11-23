//! Contract 31: the identity of a process and the end of a recorded one. The
//! rules are in `docs/interfaces/hbs_rpc.md`, section "SafeOnEof와 장비 연결의
//! 넓힘 (계약 31과 단위 33a)". Identity is checked and acted on through one handle.
use crate::Error;

/// A process as the OS knows it: its identifier and the creation time the OS
/// gave it. Two stamps name the same process only when both parts are equal;
/// an identifier alone may name a later process. A plain value: a store
/// writes it as two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessStamp {
    pub pid: u32,
    /// The creation time as the OS gave it (Windows: the creation FILETIME
    /// of `GetProcessTimes` as one number). Compared for equality only,
    /// never read as a time of any clock.
    pub created: u64,
}

/// What `end_recorded` found under a stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// The process of the stamp was running; it was ended and its end seen.
    Ended,
    /// The identifier names a process with another creation time. It was
    /// left untouched.
    NotThatProcess,
    /// No process runs under the stamp: the identifier names no process, or
    /// the process of the stamp has already exited.
    Gone,
}

/// Read-only observation of a PID and creation marker through one retained handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedLife {
    Alive,
    NotThatProcess,
    Gone,
}

pub async fn recorded_life(stamp: ProcessStamp) -> Result<RecordedLife, Error> {
    crate::task::background("rpc-recorded-life", move || {
        crate::platform::recorded_life(stamp)
    })
    .await
}

/// The stamp of this process.
pub fn own_stamp() -> Result<ProcessStamp, Error> {
    crate::platform::own_stamp()
}

/// End the process of `stamp` when it still runs with that creation time,
/// and wait for its end. Never by name, never a process tree.
pub async fn end_recorded(stamp: ProcessStamp) -> Result<Recorded, Error> {
    crate::task::background("rpc-end-recorded", move || {
        crate::platform::end_recorded(stamp)
    })
    .await
}
