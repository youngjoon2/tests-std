//! Contract 31: the identity of a process and the end of a recorded one. The
//! rules are in `docs/interfaces/hbs_rpc.md`, section "SafeOnEof와 장비 연결의
//! 넓힘 (계약 31과 단위 33a)". Stage stub: every entry answers
//! `NotInThisStage` and opens, reads or ends no process (S3-N1 fills them).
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

/// The stamp of this process.
pub fn own_stamp() -> Result<ProcessStamp, Error> {
    Err(Error::not_in_this_stage(
        "own_stamp",
        "the stamp of this process",
    ))
}

/// End the process of `stamp` when it still runs with that creation time,
/// and wait for its end. Never by name, never a process tree.
pub async fn end_recorded(stamp: ProcessStamp) -> Result<Recorded, Error> {
    let _ = stamp;
    Err(Error::not_in_this_stage(
        "end_recorded",
        "ending a recorded process",
    ))
}
