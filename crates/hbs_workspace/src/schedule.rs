//! The schedule of the analyses (`hbs_workspace.md` 27.31 item 2): per document at most one
//! analysis runs and one waits, and a newer key replaces the waiting one; over all documents at
//! most a bound run, and the document whose waiting key was set last starts first. gpui does
//! not stop a running closure, so the bound is on what is started: a running analysis keeps its
//! place until it ends, also after its document was closed.
//!
//! The schedule is plain data: it starts nothing itself. The analysis service asks it what to
//! start and tells it what ended.

use std::collections::HashMap;
use std::hash::Hash;

/// What runs and what waits.
#[derive(Debug)]
pub(crate) struct Schedule<D, K> {
    bound: usize,
    /// How many analyses run, all documents together.
    running: usize,
    /// The number the next waiting key is marked with: the higher, the later it was set.
    next_mark: u64,
    slots: HashMap<D, Slot<K>>,
}

/// One document's analyses.
#[derive(Debug)]
struct Slot<K> {
    running: Option<K>,
    /// The key that waits and the number of the moment it was set.
    waiting: Option<(K, u64)>,
    /// The document was closed: nothing more waits for it, and the slot goes when its running
    /// analysis ends.
    closed: bool,
}

impl<D: Copy + Eq + Hash, K: Clone + PartialEq> Schedule<D, K> {
    /// A schedule that runs at most `bound` analyses at a time.
    pub(crate) fn new(bound: usize) -> Self {
        Schedule {
            bound,
            running: 0,
            next_mark: 0,
            slots: HashMap::new(),
        }
    }

    /// Asks for an analysis of `doc` with `key`. A key that runs already is not asked for
    /// again (and what waited is dropped: the running one is the wanted one); a key that waits
    /// already keeps its place. Otherwise `key` waits in place of what waited, marked as the
    /// latest. The answer is the key that waited before and no longer does.
    pub(crate) fn want(&mut self, doc: D, key: K) -> Option<K> {
        let slot = self.slots.entry(doc).or_insert(Slot {
            running: None,
            waiting: None,
            closed: false,
        });
        if slot.closed {
            return None;
        }
        if slot.running.as_ref() == Some(&key) {
            return slot.waiting.take().map(|(waited, _)| waited);
        }
        if slot
            .waiting
            .as_ref()
            .is_some_and(|(waiting, _)| *waiting == key)
        {
            return None;
        }
        let mark = self.next_mark;
        self.next_mark += 1;
        slot.waiting.replace((key, mark)).map(|(waited, _)| waited)
    }

    /// The key that waits for `doc`, if any.
    pub(crate) fn waiting(&self, doc: D) -> Option<&K> {
        self.slots
            .get(&doc)
            .and_then(|slot| slot.waiting.as_ref().map(|(key, _)| key))
    }

    /// Starts the next analysis when the bound allows it: among the documents whose key waits
    /// and whose analysis does not run, the one whose key was set last. The answer is that
    /// document and key, which now run.
    pub(crate) fn next(&mut self) -> Option<(D, K)> {
        if self.running >= self.bound {
            return None;
        }
        let (doc, slot) = self
            .slots
            .iter_mut()
            .filter(|(_, slot)| slot.running.is_none() && slot.waiting.is_some())
            .max_by_key(|(_, slot)| slot.waiting.as_ref().map(|(_, mark)| *mark))?;
        let (key, _) = slot.waiting.take()?;
        slot.running = Some(key.clone());
        self.running += 1;
        Some((*doc, key))
    }

    /// The running analysis of `doc` ended; its place is free.
    pub(crate) fn finished(&mut self, doc: D) {
        let Some(slot) = self.slots.get_mut(&doc) else {
            return;
        };
        if slot.running.take().is_some() {
            self.running -= 1;
        }
        if slot.closed {
            self.slots.remove(&doc);
        }
    }

    /// `doc` was closed: what waited for it is dropped and given back; what runs keeps its
    /// place until it ends.
    pub(crate) fn close(&mut self, doc: D) -> Option<K> {
        let slot = self.slots.get_mut(&doc)?;
        let waited = slot.waiting.take().map(|(key, _)| key);
        if slot.running.is_some() {
            slot.closed = true;
        } else {
            self.slots.remove(&doc);
        }
        waited
    }
}

#[cfg(test)]
mod tests {
    use super::Schedule;

    /// Starts what the schedule allows, in order.
    fn started(schedule: &mut Schedule<char, u32>) -> Vec<(char, u32)> {
        std::iter::from_fn(|| schedule.next()).collect()
    }

    /// One analysis runs per document: a second key waits until the first ends.
    #[test]
    fn one_runs_and_one_waits_per_document() {
        let mut schedule = Schedule::new(2);
        assert_eq!(schedule.want('a', 1), None);
        assert_eq!(started(&mut schedule), [('a', 1)]);
        assert_eq!(schedule.want('a', 2), None);
        assert_eq!(schedule.waiting('a'), Some(&2));
        assert_eq!(started(&mut schedule), []);
        schedule.finished('a');
        assert_eq!(started(&mut schedule), [('a', 2)]);
        assert_eq!(schedule.waiting('a'), None);
    }

    /// A newer key replaces the waiting one, which never starts; the key that runs or waits
    /// already is not asked for twice.
    #[test]
    fn a_newer_key_replaces_the_waiting_one() {
        let mut schedule = Schedule::new(2);
        schedule.want('a', 1);
        assert_eq!(started(&mut schedule), [('a', 1)]);
        assert_eq!(schedule.want('a', 2), None);
        assert_eq!(schedule.want('a', 3), Some(2));
        assert_eq!(schedule.want('a', 3), None);
        schedule.finished('a');
        assert_eq!(started(&mut schedule), [('a', 3)]);
        // The running key again: nothing waits for it.
        assert_eq!(schedule.want('a', 4), None);
        assert_eq!(schedule.want('a', 3), Some(4));
        assert_eq!(schedule.waiting('a'), None);
        schedule.finished('a');
        assert_eq!(started(&mut schedule), []);
    }

    /// At most the bound run over all documents; the document whose key was set last starts
    /// first, and a freed place goes to the next one.
    #[test]
    fn the_bound_holds_over_all_documents_and_the_latest_starts_first() {
        let mut schedule = Schedule::new(2);
        schedule.want('a', 1);
        schedule.want('b', 1);
        schedule.want('c', 1);
        // `a` changed again after `b` and `c`: it is the latest.
        schedule.want('a', 2);
        assert_eq!(started(&mut schedule), [('a', 2), ('c', 1)]);
        schedule.want('d', 1);
        assert_eq!(started(&mut schedule), []);
        schedule.finished('c');
        assert_eq!(started(&mut schedule), [('d', 1)]);
        schedule.finished('a');
        schedule.finished('d');
        assert_eq!(started(&mut schedule), [('b', 1)]);
    }

    /// A closed document drops what waited and asks for nothing more; its running analysis
    /// keeps its place until it ends.
    #[test]
    fn a_closed_document_keeps_its_running_place_until_it_ends() {
        let mut schedule = Schedule::new(1);
        schedule.want('a', 1);
        assert_eq!(started(&mut schedule), [('a', 1)]);
        schedule.want('a', 2);
        schedule.want('b', 1);
        assert_eq!(schedule.close('a'), Some(2));
        assert_eq!(schedule.want('a', 3), None);
        assert_eq!(started(&mut schedule), []);
        schedule.finished('a');
        assert_eq!(started(&mut schedule), [('b', 1)]);
        // A document closed while nothing ran leaves nothing.
        schedule.want('c', 1);
        assert_eq!(schedule.close('c'), Some(1));
        schedule.finished('b');
        assert_eq!(started(&mut schedule), []);
    }
}
