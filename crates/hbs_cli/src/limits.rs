//! The real-time limits of the host and the deadline of every call (decision OD-40,
//! `hbs_cli.md` section 5), and the bounds of contract 50 and unit 29f (`hbs_cli.md` 20.10 and
//! 21.4, 21.5). They are engine constants (ST-3, RS-5): no option and no setting changes them.

use std::time::Duration;

/// The credit a subscription starts with (the `credit` of `device.subscribe`), and the credit
/// the host gives back after each `device.event` it handed to the engine (rule B8 of
/// `hbs_wire.md` 17.2, `hbs_cli.md` 21.4), or, once the run is stopping, after each it read
/// and no longer hands over (`hbs_cli.md` 21.3, the abort path).
///
/// Reason: one message in flight per stream makes the host's k-th line a function of the
/// lines it received before, so a session has one interleaving and its transcript fixes it
/// (`hbs_wire.md` 17.1). A stream with more than one message for an instant waits one credit
/// line for each, which costs nothing on the virtual clock.
pub const STREAM_CREDIT: u64 = 1;

/// The subscriptions one connection may hold. One more is refused before it is sent: its
/// `Input::Subscribed` is `NotSent` and nothing is written (rule B8, `hbs_cli.md` 21.4).
///
/// Reason: every credit line goes out on the `Flow` lane of `hbs_rpc`, which has
/// [`hbs_rpc::FLOW_SEND_SLOTS`] slots; with at most one waiting credit line per stream the
/// lane never refuses one (`hbs_rpc.md`). Both bounds below are asserted at compile time.
///
/// What the second bound gives, and what it does not (`hbs_cli.md` 21.4): the messages all
/// streams may have in flight under their credit (`STREAM_BUDGET` times [`STREAM_CREDIT`])
/// are fewer than the slots of the receive queue ([`hbs_rpc::EVENT_CAPACITY`]), so the
/// stream messages of an adapter that keeps to its credit never fill that queue by
/// themselves. That is all. The queue also holds the lossy items (`log`, lines that are no
/// message) and the stderr pieces that came while the host was not draining it, up to bounds
/// `hbs_rpc` keeps to itself (`hbs_rpc.md` "받는 쪽 분류": about half the queue for lossy
/// items, all but one slot for stderr); with those queued, a `device.event` within its credit
/// can meet a full queue, and `hbs_rpc` then ends the connection that carries `device.safe`.
/// Nor does the host see an adapter that sends past its credit: it gives each credit back
/// before it reads the next message. So "telemetry cannot swamp the link that carries
/// `device.safe`" (design 4, B8 of `hbs_wire.md` 17.2) is not a guarantee of this build: it
/// is an item of the stage-3 safety gate (S2-C decisions 39 item 5).
pub const STREAM_BUDGET: usize = 8;

const _: () = assert!(STREAM_BUDGET <= hbs_rpc::FLOW_SEND_SLOTS);
const _: () = assert!((STREAM_BUDGET as u64) * STREAM_CREDIT < hbs_rpc::EVENT_CAPACITY as u64);

/// How many `log` messages of one run the host writes to its error stream, one line each;
/// after them one line counts the ones not shown (`hbs_cli.md` 21.5).
///
/// Reason: `log` is lossy by design (design 4 "손실 허용") and never enters the record. A
/// chatty adapter must not bury the host's own messages of the run under its lines, and a
/// hundred lines are enough to read what an adapter says about one run; the count keeps the
/// rest visible as a number.
pub const LOG_LINES_MAX: usize = 100;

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
