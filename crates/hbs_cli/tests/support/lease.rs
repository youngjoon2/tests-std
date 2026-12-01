//! The control side's heartbeat of the process tests of the engine mode: the one copy (BB3,
//! FN-F16, J96 12). Before, eight tests each had their own.

use hbs_rpc::Connection;
use hbs_wire::{control as c, device::Body};
use std::time::{Duration, Instant};

/// The app's heartbeat interval (`hbs_engine_client::HEARTBEAT_INTERVAL_MS`), well inside the
/// engine's 3 s lease (`hbs_cli.md` 22.5). The lease is the product's and stays.
pub const HEARTBEAT: Duration = Duration::from_millis(500);

/// The control owner's one real-time bound: a heartbeat each [`HEARTBEAT`], sent when it is due
/// whatever else the engine writes, so a run slowed by load keeps its control and the event a
/// case waits for decides its end (FU3-ENG L1, F3). Before FU3-ENG a heartbeat went only after a
/// quiet half second: a run whose progress kept coming, or a wait for an answer, sent none and
/// lost its control at 3 s.
pub struct Lease {
    due: Instant,
}

impl Lease {
    /// A lease whose first heartbeat is due at once.
    pub fn new() -> Self {
        Self {
            due: Instant::now(),
        }
    }

    /// Sends the heartbeat on `connection` when it is due; the time until the next one.
    pub fn keep(&mut self, connection: &Connection) -> Duration {
        let now = Instant::now();
        if now >= self.due {
            connection
                .notify(
                    c::Method::Heartbeat.as_str(),
                    Some(&c::Heartbeat {}.encode().unwrap()),
                )
                .unwrap();
            self.due = now + HEARTBEAT;
        }
        self.due.saturating_duration_since(now)
    }
}
