//! Deadline wait on the caller's thread (contract 20, decision OD-38).
use std::{
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
    thread::{self, Thread},
    time::{Duration, Instant},
};

/// The limit of one `wait_until` call passed before the future was ready.
/// It says nothing about the peer: the future is unchanged, nothing was
/// cancelled or sent, and a later result still reaches the same future.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elapsed;

/// Drive `future` on the calling thread until it is ready or `limit` has
/// passed since this call, measured with the monotonic clock (`Instant`).
///
/// The future is borrowed, never dropped or cancelled: after `Elapsed` the
/// caller still holds it and may wait again. The future is polled before the
/// limit is looked at, also with a zero limit, and again after every wake of
/// the thread, so a result that arrived while the thread was parked is
/// returned even when the limit passed meanwhile. No thread, timer or runtime
/// is created: between polls the calling thread parks until the future's
/// waker or the remaining time wakes it.
pub fn wait_until<F: Future + Unpin>(
    future: &mut F,
    limit: Duration,
) -> Result<F::Output, Elapsed> {
    let start = Instant::now();
    // `elapsed` is monotonic: a wall-clock change neither ends nor extends
    // the wait. A spurious return from `park_timeout` only polls again.
    drive(future, limit, || start.elapsed(), thread::park_timeout)
}

/// The loop of `wait_until` with its clock and its park injected, so the
/// order of polls, limit checks and parks is tested without real time.
fn drive<F: Future + Unpin>(
    future: &mut F,
    limit: Duration,
    mut waited: impl FnMut() -> Duration,
    mut park: impl FnMut(Duration),
) -> Result<F::Output, Elapsed> {
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(output) = Pin::new(&mut *future).poll(&mut context) {
            return Ok(output);
        }
        let waited = waited();
        if waited >= limit {
            return Err(Elapsed);
        }
        park(limit - waited);
    }
}

/// Wakes the thread that called `wait_until`. A wake that arrives between a
/// pending poll and `park_timeout` is kept by the thread's park token.
struct Unpark(Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::future::{pending, poll_fn};

    const LIMIT: Duration = Duration::from_secs(1);
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    /// A clock that answers the given readings in order and fails the test
    /// when it is read more often than the case expects.
    fn clock(readings: Vec<Duration>) -> impl FnMut() -> Duration {
        let mut readings = readings.into_iter();
        move || {
            readings
                .next()
                .expect("clock read more often than expected")
        }
    }

    #[test]
    fn a_ready_future_is_returned_before_the_clock_is_read() {
        // Zero limit: the first poll still wins; no clock read, no park.
        let mut parks = Vec::new();
        let result = drive(
            &mut futures::future::ready(3),
            Duration::ZERO,
            clock(vec![]),
            |d| parks.push(d),
        );
        assert_eq!(result, Ok(3));
        assert!(parks.is_empty());
    }

    #[test]
    fn each_pending_poll_checks_the_limit_and_parks_only_for_the_rest() {
        // Readings 300 ms and 900 ms leave 700 ms and 100 ms; the reading at
        // the limit itself (1 s) is Elapsed, without a third park.
        let mut parks = Vec::new();
        let result = drive(
            &mut pending::<()>(),
            LIMIT,
            clock(vec![ms(300), ms(900), ms(1000)]),
            |d| parks.push(d),
        );
        assert_eq!(result, Err(Elapsed));
        assert_eq!(parks, [ms(700), ms(100)]);
    }

    #[test]
    fn a_result_that_arrived_while_parked_wins_over_a_passed_limit() {
        // The future becomes ready without waking anyone, as a reply can land
        // while the thread sleeps out the rest of the limit. The clock says
        // the limit has passed when the park returns: the poll comes first.
        let mut polls = 0;
        let mut future = poll_fn(|_| {
            polls += 1;
            if polls == 1 {
                Poll::Pending
            } else {
                Poll::Ready(polls)
            }
        });
        let mut parks = Vec::new();
        let result = drive(&mut future, LIMIT, clock(vec![ms(0)]), |d| parks.push(d));
        assert_eq!(result, Ok(2));
        assert_eq!(parks, [LIMIT]);
    }

    #[test]
    fn a_spurious_return_from_park_polls_again_and_keeps_the_same_limit() {
        // Two parks return early without the future being ready; the limit
        // is still measured from the start, not restarted per park.
        let mut parks = Vec::new();
        let result = drive(
            &mut pending::<()>(),
            LIMIT,
            clock(vec![ms(0), ms(10), ms(20), ms(1500)]),
            |d| parks.push(d),
        );
        assert_eq!(result, Err(Elapsed));
        assert_eq!(parks, [ms(1000), ms(990), ms(980)]);
    }
}
