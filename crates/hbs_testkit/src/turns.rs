//! The turns of the supervised cases of one test process (FU3-CONF).
//!
//! A case supervised with `supervise` takes a shared turn: shared cases run their workers side
//! by side. A case supervised with `supervise_alone` takes an alone turn: its worker runs while
//! no other supervised case of the process runs. An alone turn waits until the shared turns held
//! now are given back, and a shared turn asked for while an alone turn waits or is held waits
//! until no alone turn waits or is held. So an alone case is never kept waiting by shared cases
//! that come after it, and the wait of every case ends when the bounded cases before it end.
//! Turns are of this process only: another test process is not held back.
//!
//! The waits end on events (a turn given back), never on a clock. A turn is given back when it is
//! dropped, also while its case unwinds from a panic.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// How a supervised case shares its test process with the other supervised cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// Beside the other shared cases.
    Shared,
    /// While no other supervised case runs.
    Alone,
}

/// A case that waits for its turn.
struct Waiting {
    test_name: String,
    sharing: Sharing,
}

impl Waiting {
    fn is(&self, test_name: &str, sharing: Sharing) -> bool {
        self.test_name == test_name && self.sharing == sharing
    }
}

struct State {
    /// Shared turns held now.
    shared: usize,
    /// An alone turn is held now.
    alone: bool,
    /// The cases that wait for their turn, in the order they asked.
    waiting: Vec<Waiting>,
}

impl State {
    fn alone_waits(&self) -> bool {
        self.waiting
            .iter()
            .any(|waiting| waiting.sharing == Sharing::Alone)
    }

    fn free_for(&self, sharing: Sharing) -> bool {
        match sharing {
            Sharing::Shared => !self.alone && !self.alone_waits(),
            Sharing::Alone => !self.alone && self.shared == 0,
        }
    }
}

/// The turns of one test process.
pub(crate) struct Turns {
    state: Mutex<State>,
    changed: Condvar,
}

/// The turns of this test process, which `supervise` and `supervise_alone` take.
pub(crate) static TURNS: Turns = Turns::new();

/// A turn held. Dropping it gives it back.
#[must_use = "the turn is given back when it is dropped"]
pub(crate) struct Turn<'a> {
    turns: &'a Turns,
    sharing: Sharing,
}

impl Turns {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                shared: 0,
                alone: false,
                waiting: Vec::new(),
            }),
            changed: Condvar::new(),
        }
    }

    /// The state. No code that can panic runs while it is locked (counters, the waiting list,
    /// condition waits), so the lock is never poisoned by this module; taking the guard out of a
    /// poisoned lock keeps the drop of a turn free of a second panic.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for the turn of `test_name` (event: a turn given back) and takes it.
    pub(crate) fn take(&self, test_name: &str, sharing: Sharing) -> Turn<'_> {
        let mut state = self.state();
        state.waiting.push(Waiting {
            test_name: test_name.to_owned(),
            sharing,
        });
        self.changed.notify_all();
        while !state.free_for(sharing) {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        // Two waiting entries of the same name and sharing are alike, so either is this one.
        if let Some(at) = state
            .waiting
            .iter()
            .position(|waiting| waiting.is(test_name, sharing))
        {
            state.waiting.remove(at);
        }
        match sharing {
            Sharing::Shared => state.shared += 1,
            Sharing::Alone => state.alone = true,
        }
        self.changed.notify_all();
        Turn {
            turns: self,
            sharing,
        }
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut state = self.turns.state();
        match self.sharing {
            Sharing::Shared => state.shared -= 1,
            Sharing::Alone => state.alone = false,
        }
        self.turns.changed.notify_all();
    }
}

#[cfg(test)]
impl Turns {
    /// Waits, up to `limit`, until `test_name` waits for a turn of `sharing`; true when seen.
    /// The limit bounds a broken case only.
    pub(crate) fn seen_waiting(
        &self,
        test_name: &str,
        sharing: Sharing,
        limit: std::time::Duration,
    ) -> bool {
        let waits = |state: &State| {
            state
                .waiting
                .iter()
                .any(|waiting| waiting.is(test_name, sharing))
        };
        let (state, _) = self
            .changed
            .wait_timeout_while(self.state(), limit, |state| !waits(state))
            .unwrap_or_else(PoisonError::into_inner);
        waits(&state)
    }
}

#[cfg(test)]
mod tests {
    //! The turns with threads of this test and no process: who waits for whom. Each wait has a
    //! generous limit that only bounds a broken case. The threads are not joined: a thread that a
    //! broken turn keeps waiting fails its test at the limit instead of holding the run.
    use super::*;
    use std::{
        sync::{
            Arc,
            mpsc::{self, Receiver, Sender, TryRecvError},
        },
        thread,
        time::Duration,
    };

    const LIMIT: Duration = Duration::from_secs(60);

    /// Takes the turn of `test_name` on a thread of its own, says so on `entered`, then holds it
    /// until `release` sends or is dropped (`None`: gives it back at once).
    fn taker(
        turns: &Arc<Turns>,
        test_name: &'static str,
        sharing: Sharing,
        entered: &Sender<&'static str>,
        release: Option<Receiver<()>>,
    ) -> thread::JoinHandle<()> {
        let turns = Arc::clone(turns);
        let entered = entered.clone();
        thread::spawn(move || {
            let _turn = turns.take(test_name, sharing);
            entered.send(test_name).unwrap();
            if let Some(release) = release {
                // Err: the test ended; the turn is given back either way.
                let _ = release.recv();
            }
        })
    }

    #[test]
    fn an_alone_turn_waits_for_the_shared_turns_and_holds_back_the_shared_turns_asked_meanwhile() {
        // Mutations: the alone turn is taken beside a shared one, a shared turn asked while the
        // alone turn waits is taken first (the alone case could wait for every shared case of
        // the process), or a shared turn is taken while the alone turn is held.
        let turns = Arc::new(Turns::new());
        let (entered, events) = mpsc::channel();
        let first = turns.take("first", Sharing::Shared);
        let (release, released) = mpsc::channel();
        taker(&turns, "alone", Sharing::Alone, &entered, Some(released));
        assert!(turns.seen_waiting("alone", Sharing::Alone, LIMIT));
        taker(&turns, "late", Sharing::Shared, &entered, None);
        assert!(turns.seen_waiting("late", Sharing::Shared, LIMIT));
        assert_eq!(events.try_recv(), Err(TryRecvError::Empty));
        drop(first);
        assert_eq!(events.recv_timeout(LIMIT), Ok("alone"));
        assert!(turns.seen_waiting("late", Sharing::Shared, Duration::ZERO));
        assert_eq!(events.try_recv(), Err(TryRecvError::Empty));
        release.send(()).unwrap();
        assert_eq!(events.recv_timeout(LIMIT), Ok("late"));
    }

    #[test]
    fn shared_turns_are_held_together_and_alone_turns_one_at_a_time() {
        // Mutations: a shared turn waits for another shared turn (the shared cases of a process
        // would run one by one), or two alone turns are held at once.
        let turns = Arc::new(Turns::new());
        let (entered, events) = mpsc::channel();
        let first = turns.take("first", Sharing::Shared);
        let (release, released) = mpsc::channel();
        taker(&turns, "second", Sharing::Shared, &entered, Some(released));
        assert_eq!(events.recv_timeout(LIMIT), Ok("second"));
        drop(first);
        release.send(()).unwrap();
        let one = turns.take("one", Sharing::Alone);
        taker(&turns, "other", Sharing::Alone, &entered, None);
        assert!(turns.seen_waiting("other", Sharing::Alone, LIMIT));
        assert_eq!(events.try_recv(), Err(TryRecvError::Empty));
        drop(one);
        assert_eq!(events.recv_timeout(LIMIT), Ok("other"));
    }

    #[test]
    fn the_turn_of_a_case_that_panics_is_given_back() {
        // Mutation: the turn is given back only when its case returns, so a failed alone case
        // keeps every later case of the process waiting.
        let turns = Arc::new(Turns::new());
        let failing = Arc::clone(&turns);
        let failed = thread::spawn(move || {
            let _turn = failing.take("failing", Sharing::Alone);
            panic!("the case failed while it held its turn");
        });
        assert!(failed.join().is_err());
        let (entered, events) = mpsc::channel();
        taker(&turns, "after", Sharing::Shared, &entered, None);
        assert_eq!(events.recv_timeout(LIMIT), Ok("after"));
    }
}
