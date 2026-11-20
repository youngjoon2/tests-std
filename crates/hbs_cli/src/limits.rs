//! The real-time limits of the host and the deadline of every call (decision OD-40,
//! `hbs_cli.md` section 5). They are engine constants (ST-3): no option and no setting
//! changes them.

use std::time::Duration;

/// The `deadline_ms` the engine puts on every call (`RunConfig::call_deadline_ms`).
///
/// Reason: 5 s is far above anything a stage-1 twin needs (it answers at once and never
/// waits) and short enough that an adapter honouring it reports a stuck call well before a
/// person gives up. It travels in every request, so the reference transcripts fix it.
pub const CALL_DEADLINE_MS: u64 = 5000;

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
