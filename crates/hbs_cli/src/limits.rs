//! The real-time limits of the host and the deadline of every call (decision OD-40,
//! `hbs_cli.md` section 5), and the bounds of contract 50 and unit 29f (`hbs_cli.md` 20.10 and
//! 21.4, 21.5). They are engine constants (ST-3, RS-5): no option and no setting changes them.

use std::time::Duration;

pub use hbs_link::{CALL_DEADLINE_MS, LOG_LINES_MAX, STREAM_BUDGET, STREAM_CREDIT};

/// How many type files one run gives the simulator (`--input type`, one per type a role of
/// the run's profile uses, `hbs_sim.md` 18.1). More is the load error
/// `CliError::TooManyTypes` (`hbs_cli.md` 20.4, 20.10).
///
/// Reason: the Windows command line bounds the argument vector of `hbs-sim.exe` (32 767
/// UTF-16 units). One group `--input type <digest> <path>` takes at most about 350 units with
/// a path of the classic length, so 32 groups, the profile chain of
/// [`hbs_files::PROFILE_CHAIN_MAX`] files and the model stay far inside it. The example
/// profiles of design 14 use five types.
pub const TYPE_INPUTS_MAX: usize = 32;

/// Real-time limits that bound a broken simulator host. They are about the liveness of
/// `hbs-sim.exe` only, never about test time: test time is virtual (plan 3.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostLimits {
    /// How long the host waits for one reply. A reply that does not arrive in time makes
    /// the simulator lost (`Input::PortLost` with `Written(Deadline)`).
    pub sim_reply: Duration,
    /// How long the host waits for the simulator to exit after its stdin was closed. A host
    /// that is still running is recorded as `sim_not_exited` and is not killed.
    pub reap: Duration,
}

impl HostLimits {
    /// The limits of the product.
    ///
    /// Reasons: `sim_reply` (10 s) is above [`CALL_DEADLINE_MS`] so that an adapter that
    /// honours the call deadline always answers first; a twin answers at once, so only a
    /// broken or hung simulator reaches it. `reap` (5 s) bounds the wait for an orderly
    /// exit after `shutdown` and end of input; the simulator holds no device, so nothing
    /// unsafe is left when it is exceeded, and the host says so instead of waiting forever.
    pub const PRODUCT: HostLimits = HostLimits {
        sim_reply: Duration::from_secs(10),
        reap: Duration::from_secs(5),
    };
}
