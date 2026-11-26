//! Real speed of a simulation run (FX-START, FR-GAP-14; SIM-4: "실제 속도로 맞춰 보는 것은 UI
//! 상태다"; design 7 "시간, 정직하게" and "시간은 가상이다").
//!
//! The virtual time of a simulation is the engine's, and it moves only in the engine's waits. At
//! real speed a wait from `from` to `to` is sent as the one `sim.advance { to }` the virtual
//! clock sends, once the wall clock went `to - from` from the wait's start
//! (`session::Drive::paced`): the simulator, the engine and the record get the same exchanges as
//! at virtual speed, so the record does not change, and no virtual instant is reached before the
//! wall clock has gone as far. The wall time a wait takes is counted from its own start: a
//! debugger's hold, a slow host or a pause outside a wait is never caught up.
//!
//! A wait that a stream message ends early (the simulator stops at its first item, at `x` before
//! `to`) leaves the run behind the wall clock by `to - x`; that much of the next waits is not
//! waited again ([`Pacer::length`]), so over a run the wall clock and the virtual one go alike,
//! and the run is never ahead.

use std::time::{Duration, Instant};

use hbs_schema::Nanos;

/// How long the waits of a run take on the wall clock.
#[derive(Debug, Default)]
pub(crate) struct Pacer {
    /// The virtual nanoseconds the run is behind the wall clock by the waits that ended before
    /// their end (`to - x` of each), less what the waits after them did not wait again.
    behind: u64,
}

impl Pacer {
    /// The wall time the wait from `from` to `to` takes from its start: its virtual length, less
    /// what the run is behind (that much is taken off the time it is behind).
    pub(crate) fn length(&mut self, from: Nanos, to: Nanos) -> Duration {
        let length = to.0.saturating_sub(from.0);
        let taken = length.min(self.behind);
        self.behind -= taken;
        Duration::from_nanos(length - taken)
    }

    /// The wait to `to` reached `reached` (before `to` when a stream message ended it): the run
    /// is behind the wall clock by the rest.
    pub(crate) fn reached(&mut self, to: Nanos, reached: Nanos) {
        let rest = to.0.saturating_sub(reached.0);
        self.behind = self.behind.saturating_add(rest);
    }
}

/// The wall instant a wait that starts at `started` and takes `length` ends; `None` when it is
/// beyond what the system's instants hold.
pub(crate) fn due(started: Instant, length: Duration) -> Option<Instant> {
    started.checked_add(length)
}

#[cfg(test)]
mod tests {
    //! The pacing's arithmetic (AGENTS 12: no clock, no sleep). The slips each catches: a wait
    //! shorter than its virtual length on the wall clock (the simulation ahead of the wall
    //! clock), the time behind taken off twice or not at all, a wait that ended at its end
    //! counted as behind, a length below zero.

    use super::*;

    fn ms(n: u64) -> Nanos {
        Nanos(n * 1_000_000)
    }

    fn wall_ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_wait_takes_its_virtual_length_on_the_wall_clock() {
        let mut pacer = Pacer::default();
        assert_eq!(pacer.length(ms(0), ms(5000)), wall_ms(5000));
        pacer.reached(ms(5000), ms(5000));
        assert_eq!(pacer.length(ms(5000), ms(5300)), wall_ms(300));
        // A wait whose end is not after its start takes no time.
        assert_eq!(pacer.length(ms(400), ms(400)), wall_ms(0));
        assert_eq!(pacer.length(ms(400), ms(100)), wall_ms(0));
        let start = Instant::now();
        assert_eq!(due(start, wall_ms(300)), Some(start + wall_ms(300)));
    }

    #[test]
    fn a_wait_a_stream_message_ended_early_is_taken_off_the_next_waits_once() {
        let mut pacer = Pacer::default();
        // `within 5 s`: waited five seconds, the line came at 200 ms.
        let mut waited = pacer.length(ms(0), ms(5000));
        assert_eq!(waited, wall_ms(5000));
        pacer.reached(ms(5000), ms(200));
        // The run is 4.8 s behind: the next three seconds are not waited again,
        let next = pacer.length(ms(200), ms(3200));
        assert_eq!(next, wall_ms(0));
        pacer.reached(ms(3200), ms(3200));
        // nor the 1.8 s left of it; then the waits take their length again.
        let after = pacer.length(ms(3200), ms(5200));
        assert_eq!(after, wall_ms(200));
        let last = pacer.length(ms(5200), ms(6200));
        assert_eq!(last, wall_ms(1000));
        // Over the run the wall clock went as far as the virtual one (6.2 s), never less.
        waited += next + after + last;
        assert_eq!(waited, wall_ms(6200));
    }
}
