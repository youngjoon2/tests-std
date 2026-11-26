//! Real speed of a simulation run (FX-START, FR-GAP-14; SIM-4: "실제 속도로 맞춰 보는 것은 UI
//! 상태다"; design 7 "시간, 정직하게" and "시간은 가상이다").
//!
//! The virtual time of a simulation is the engine's. At real speed it does not go ahead of the
//! wall clock: the virtual instant `v` is due at the wall instant `anchor + (v - virtual_at)`.
//! The session asks for the step of a wait that is due next and waits for the wall clock before
//! it lets the simulator reach it (`session::Drive::paced`). The time a debugger holds the run is
//! not caught up: the anchor moves on by that much when the run goes on. The run's record does
//! not change: the pacing decides only when an exchange is sent, never what it is.

use std::time::{Duration, Instant};

use hbs_schema::Nanos;

/// The most virtual time one `sim.advance` of a paced wait covers. A person sees the stream
/// messages of a wait (a console line, a level) within one step of their virtual instant, and a
/// pause lands within one step of the wall clock. A code constant (RS-5), not a setting.
pub(crate) const PACE_STEP: Duration = Duration::from_millis(10);

/// The clock the pacing reads: the system's monotonic clock in the session, a test's own clock
/// in the tests.
pub(crate) trait Wall {
    fn now(&self) -> Instant;
}

/// The system's monotonic clock.
pub(crate) struct SystemWall;

impl Wall for SystemWall {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// When each virtual instant of a run is due on the wall clock.
pub(crate) struct Pacer<W> {
    wall: W,
    /// The wall instant at which [`Pacer::virtual_at`] is due.
    anchor: Instant,
    virtual_at: Nanos,
    /// Since when a debugger holds the run, while it does.
    held: Option<Instant>,
}

impl<W: Wall> Pacer<W> {
    /// The pacing of a run whose virtual time is `now` at this wall instant.
    pub(crate) fn new(wall: W, now: Nanos) -> Self {
        let anchor = wall.now();
        Self {
            wall,
            anchor,
            virtual_at: now,
            held: None,
        }
    }

    /// The wall instant at which the virtual instant `at` is due; `None` when it is beyond what
    /// the system's instants hold. An instant before the anchor's is due at the anchor.
    pub(crate) fn due(&self, at: Nanos) -> Option<Instant> {
        self.anchor
            .checked_add(Duration::from_nanos(at.0.saturating_sub(self.virtual_at.0)))
    }

    /// The next step of a wait from the virtual instant `now` to `to`: the instant it reaches
    /// (at most [`PACE_STEP`] after `now`, never after `to`) and the wall instant it is due.
    pub(crate) fn step(&self, now: Nanos, to: Nanos) -> (Nanos, Option<Instant>) {
        let step = u64::try_from(PACE_STEP.as_nanos()).unwrap_or(u64::MAX);
        let target = Nanos(to.0.min(now.0.saturating_add(step)));
        (target, self.due(target))
    }

    /// A debugger holds the run from now on. Holding while held changes nothing.
    pub(crate) fn hold(&mut self) {
        if self.held.is_none() {
            self.held = Some(self.wall.now());
        }
    }

    /// The run goes on: the time it was held is not caught up. Without a hold, nothing changes.
    pub(crate) fn release(&mut self) {
        if let Some(since) = self.held.take() {
            let held = self.wall.now().saturating_duration_since(since);
            if let Some(anchor) = self.anchor.checked_add(held) {
                self.anchor = anchor;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! The pacing with an injected clock (AGENTS 12: time logic is tested with an injected
    //! clock, no sleep). The slips each catches: a virtual instant due before the wall clock
    //! reaches it (the simulation ahead of the wall clock), a step longer than `PACE_STEP` or
    //! past the wait's end, a held time caught up after the hold (the run racing to make up the
    //! pause), a hold that moves the anchor twice, a release without a hold that moves it.

    use super::*;
    use std::cell::Cell;

    /// A clock the test moves by hand.
    struct Hand<'c>(&'c Cell<Instant>);

    impl Wall for Hand<'_> {
        fn now(&self) -> Instant {
            self.0.get()
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn virtual_ms(n: u64) -> Nanos {
        Nanos(n * 1_000_000)
    }

    #[test]
    fn a_virtual_instant_is_due_when_the_wall_clock_has_gone_as_far() {
        let start = Instant::now();
        let clock = Cell::new(start);
        let pacer = Pacer::new(Hand(&clock), virtual_ms(0));
        assert_eq!(pacer.due(virtual_ms(0)), Some(start));
        assert_eq!(pacer.due(virtual_ms(5000)), Some(start + ms(5000)));
        // The wall clock moving does not move when an instant is due.
        clock.set(start + ms(1234));
        assert_eq!(pacer.due(virtual_ms(5000)), Some(start + ms(5000)));
        // A run that starts later in virtual time is anchored at its own instant.
        let later = Pacer::new(Hand(&clock), virtual_ms(200));
        assert_eq!(later.due(virtual_ms(250)), Some(start + ms(1234) + ms(50)));
        assert_eq!(later.due(virtual_ms(100)), Some(start + ms(1234)));
    }

    #[test]
    fn a_wait_goes_in_steps_that_end_at_the_wait() {
        let start = Instant::now();
        let clock = Cell::new(start);
        let pacer = Pacer::new(Hand(&clock), virtual_ms(0));
        // A five second wait: steps of PACE_STEP, the last one ends at the wait's end.
        let to = virtual_ms(5000);
        let mut now = virtual_ms(0);
        let mut steps = 0;
        while now < to {
            let (target, due) = pacer.step(now, to);
            assert!(target > now && target <= to);
            assert!(u128::from(target.0 - now.0) <= PACE_STEP.as_nanos());
            // Never due before the wall clock reached the virtual instant.
            assert_eq!(due, Some(start + Duration::from_nanos(target.0)));
            now = target;
            steps += 1;
        }
        assert_eq!(now, to);
        assert_eq!(steps, 500);
        // A wait shorter than a step is one step to its end.
        assert_eq!(
            pacer.step(virtual_ms(3), Nanos(3_000_500)),
            (
                Nanos(3_000_500),
                Some(start + Duration::from_nanos(3_000_500))
            )
        );
    }

    #[test]
    fn the_time_a_debugger_holds_the_run_is_not_caught_up() {
        let start = Instant::now();
        let clock = Cell::new(start);
        let mut pacer = Pacer::new(Hand(&clock), virtual_ms(0));
        // Paused at two seconds of a five second wait, for ten seconds of the wall clock.
        clock.set(start + ms(2000));
        pacer.hold();
        clock.set(start + ms(7000));
        pacer.hold();
        clock.set(start + ms(12000));
        pacer.release();
        // The rest of the wait takes the three seconds it has left, from the resume on.
        assert_eq!(pacer.due(virtual_ms(5000)), Some(start + ms(15000)));
        assert_eq!(pacer.due(virtual_ms(2000)), Some(start + ms(12000)));
        // A release without a hold changes nothing.
        clock.set(start + ms(20000));
        pacer.release();
        assert_eq!(pacer.due(virtual_ms(5000)), Some(start + ms(15000)));
        // A run that is behind the wall clock (a slow host, a code command) catches up outside a
        // hold: what is due is already due, never later.
        assert!(pacer.due(virtual_ms(5000)).unwrap() < clock.get());
    }
}
