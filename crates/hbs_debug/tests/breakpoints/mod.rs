//! The breakpoint set (`hbs_debug.md` 3.1): the order of insertion, no line twice, clearing
//! and removing keep the order of the rest; turning a breakpoint off and on keeps its place
//! (계약 변경 UXR-C4).

use hbs_debug::{Breakpoint, Breakpoints};
use proptest::prelude::*;

use crate::support::line_ids;

/// A new set is empty and equal to the default one.
#[test]
fn a_new_set_is_empty() {
    let set = Breakpoints::new();
    assert!(set.entries().is_empty());
    assert_eq!(set, Breakpoints::default());
}

/// Setting keeps the order of insertion, not the order of the lines or of the ids: lines 4, 1, 3
/// set in that order stay in that order. A set that sorts, or one that orders by id, fails here.
#[test]
fn setting_keeps_the_order_of_insertion() {
    let ids = line_ids(4);
    let mut set = Breakpoints::new();
    for at in [3, 0, 2] {
        assert!(set.set(ids[at]), "line {}", at + 1);
    }
    assert_eq!(
        set.entries(),
        [
            Breakpoint::Set(ids[3]),
            Breakpoint::Set(ids[0]),
            Breakpoint::Set(ids[2]),
        ]
    );
}

/// A line set twice holds one breakpoint, at its first place, and the second call answers
/// `false` and changes nothing. A set that pushes a duplicate, or moves the line to the end,
/// fails here.
#[test]
fn a_line_holds_one_breakpoint() {
    let ids = line_ids(3);
    let mut set = Breakpoints::new();
    set.set(ids[1]);
    set.set(ids[2]);
    let before = set.clone();
    assert!(!set.set(ids[1]));
    assert_eq!(set, before);
    assert_eq!(set.entries().len(), 2);
}

/// Clearing a line takes off its breakpoint only and keeps the order of the others; clearing a
/// line without one answers `false` and changes nothing.
#[test]
fn clearing_takes_off_one_line_and_keeps_the_order() {
    let ids = line_ids(4);
    let mut set = Breakpoints::new();
    for at in [2, 0, 3, 1] {
        set.set(ids[at]);
    }
    assert!(set.clear(ids[0]));
    assert_eq!(
        set.entries(),
        [
            Breakpoint::Set(ids[2]),
            Breakpoint::Set(ids[3]),
            Breakpoint::Set(ids[1]),
        ]
    );
    let before = set.clone();
    assert!(!set.clear(ids[0]));
    assert_eq!(set, before);
    assert!(set.set(ids[0]), "a cleared line can be set again");
    assert_eq!(set.entries().last(), Some(&Breakpoint::Set(ids[0])));
}

/// `contains` sees exactly the lines that hold a breakpoint.
#[test]
fn contains_sees_the_set_lines() {
    let ids = line_ids(3);
    let mut set = Breakpoints::new();
    set.set(ids[2]);
    assert_eq!(
        ids.iter().map(|id| set.contains(*id)).collect::<Vec<_>>(),
        [false, false, true]
    );
    set.clear(ids[2]);
    assert!(!set.contains(ids[2]));
}

/// `remove` takes the entry at its place and gives it back; a place past the end gives `None`
/// and changes nothing.
#[test]
fn removing_takes_the_entry_at_its_place() {
    let ids = line_ids(3);
    let mut set = Breakpoints::new();
    for id in &ids {
        set.set(*id);
    }
    assert_eq!(set.remove(1), Some(Breakpoint::Set(ids[1])));
    assert_eq!(
        set.entries(),
        [Breakpoint::Set(ids[0]), Breakpoint::Set(ids[2])]
    );
    let before = set.clone();
    assert_eq!(set.remove(2), None);
    assert_eq!(set, before);
    assert_eq!(set.remove(0), Some(Breakpoint::Set(ids[0])));
    assert_eq!(set.entries(), [Breakpoint::Set(ids[2])]);
}

/// UXR-C4 (ACC-7.47). Turning a breakpoint off keeps it in its place as `Off`; `contains` still
/// sees it and `is_on` does not; turning it on again gives `Set` in the same place. A toggle that
/// removes the entry, moves it to the end, or leaves `contains` false fails here.
#[test]
fn turning_off_keeps_the_breakpoint_in_its_place() {
    let ids = line_ids(4);
    let mut set = Breakpoints::new();
    for at in [2, 0, 3] {
        set.set(ids[at]);
    }
    assert!(set.set_enabled(ids[0], false));
    assert_eq!(
        set.entries(),
        [
            Breakpoint::Set(ids[2]),
            Breakpoint::Off(ids[0]),
            Breakpoint::Set(ids[3]),
        ]
    );
    assert!(set.contains(ids[0]));
    assert!(!set.is_on(ids[0]));
    assert!(set.is_on(ids[2]));
    let before = set.clone();
    assert!(!set.set_enabled(ids[0], false), "already off");
    assert!(!set.set_enabled(ids[1], false), "no breakpoint on the line");
    assert!(!set.set_enabled(ids[1], true), "no breakpoint on the line");
    assert_eq!(set, before);
    assert!(set.set_enabled(ids[0], true));
    assert_eq!(set.entries()[1], Breakpoint::Set(ids[0]));
    assert!(!set.set_enabled(ids[0], true), "already on");
}

/// UXR-C4. `set` on an `Off` line turns it on in its place and answers `true`; `clear` takes an
/// `Off` breakpoint away like a `Set` one. A `set` that pushes a second entry for the line, or a
/// `clear` that leaves the `Off` entry, fails here.
#[test]
fn set_turns_an_off_line_on_and_clear_takes_it_away() {
    let ids = line_ids(3);
    let mut set = Breakpoints::new();
    set.set(ids[1]);
    set.set(ids[2]);
    set.set_enabled(ids[1], false);
    assert!(set.set(ids[1]));
    assert_eq!(
        set.entries(),
        [Breakpoint::Set(ids[1]), Breakpoint::Set(ids[2])]
    );
    set.set_enabled(ids[2], false);
    assert!(set.clear(ids[2]));
    assert_eq!(set.entries(), [Breakpoint::Set(ids[1])]);
    assert!(!set.contains(ids[2]));
    assert!(!set.clear(ids[2]));
}

/// UXR-C4. A lost breakpoint is never turned on or off, also when a line of now has its id.
/// A `set_enabled` that turns `Lost` into `Set` or `Off` fails here.
#[test]
fn a_lost_breakpoint_is_not_turned_on_or_off() {
    let ids = line_ids(2);
    let mut set = Breakpoints::new();
    set.set(ids[0]);
    let lost = match hbs_debug::reattach(&set, &hbs_debug::LineMapping { links: vec![] }) {
        Ok(lost) => lost,
        Err(error) => panic!("empty mapping: {error:?}"),
    };
    assert_eq!(lost.entries(), [Breakpoint::Lost(ids[0])]);
    for on in [true, false] {
        let mut changed = lost.clone();
        assert!(!changed.set_enabled(ids[0], on));
        assert_eq!(changed, lost);
    }
}

/// One change of the property test below.
#[derive(Clone, Copy, Debug)]
enum Change {
    Set(usize),
    Clear(usize),
    Enable(usize, bool),
}

fn change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (0usize..6).prop_map(Change::Set),
        (0usize..6).prop_map(Change::Clear),
        ((0usize..6), any::<bool>()).prop_map(|(at, on)| Change::Enable(at, on)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    /// UXR-C4 (`hbs_debug.md` 「시험」). After any sequence of setting, clearing and turning on
    /// and off, the set is the one a plain model gives: lines in the order they were first set
    /// since they were last cleared, one entry per line, on or off as last asked. A toggle that
    /// moves an entry, a `set` that duplicates an `Off` line, or one that loses the order fails.
    #[test]
    fn any_toggling_keeps_the_order_and_one_entry_per_line(changes in proptest::collection::vec(change(), 0..60)) {
        let ids = line_ids(6);
        let mut set = Breakpoints::new();
        let mut model: Vec<(usize, bool)> = Vec::new();
        for change in changes {
            match change {
                Change::Set(at) => {
                    let answer = set.set(ids[at]);
                    let expected = match model.iter_mut().find(|(line, _)| *line == at) {
                        Some((_, on)) if *on => false,
                        Some((_, on)) => { *on = true; true }
                        None => { model.push((at, true)); true }
                    };
                    prop_assert_eq!(answer, expected);
                }
                Change::Clear(at) => {
                    let answer = set.clear(ids[at]);
                    let before = model.len();
                    model.retain(|(line, _)| *line != at);
                    prop_assert_eq!(answer, model.len() != before);
                }
                Change::Enable(at, on) => {
                    let answer = set.set_enabled(ids[at], on);
                    let expected = match model.iter_mut().find(|(line, _)| *line == at) {
                        Some((_, now)) if *now != on => { *now = on; true }
                        _ => false,
                    };
                    prop_assert_eq!(answer, expected);
                }
            }
            let want: Vec<Breakpoint> = model
                .iter()
                .map(|(line, on)| if *on { Breakpoint::Set(ids[*line]) } else { Breakpoint::Off(ids[*line]) })
                .collect();
            prop_assert_eq!(set.entries(), want.as_slice());
        }
    }
}
