//! Contract 31: what this process sees of the job it runs in. The rules are
//! in `docs/interfaces/hbs_rpc.md`, section "SafeOnEof와 장비 연결의 넓힘
//! (계약 31과 단위 33a)". Stage stub: every answer is `NotInThisStage`
//! (S3-N1 fills them).
use crate::Error;

/// The job check an engine makes at its start and writes in its arming
/// record. Each answer is `Ok` with what was seen, or `Err` when it could
/// not be asked, with the reason: an unknown answer is never a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Containment {
    /// This process is in a job.
    pub in_job: Result<bool, Error>,
    /// The job of this process ends its members when its last handle closes.
    /// False outside a job.
    pub kill_on_close: Result<bool, Error>,
    /// The job of this process lets a child break away from it. False
    /// outside a job.
    pub breakaway: Result<bool, Error>,
}

/// Ask the job around this process.
pub fn containment() -> Containment {
    let stub = || Err(Error::not_in_this_stage("containment", "the job check"));
    Containment {
        in_job: stub(),
        kill_on_close: stub(),
        breakaway: stub(),
    }
}
