//! The breakpoint set (`hbs_debug.md` 3.1): the order of insertion, no line twice, clearing
//! and removing keep the order of the rest. Real in the skeleton already.

use hbs_debug::{Breakpoint, Breakpoints};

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
