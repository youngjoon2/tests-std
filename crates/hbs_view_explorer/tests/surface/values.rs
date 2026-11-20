//! The expansion set and the tag filter (`hbs_view_explorer.md` 49.3, 49.5).

use std::path::Path;
use std::sync::Arc;

use hbs_view_explorer::{ExpandedSet, TagFilter};

fn names(filter: &TagFilter) -> Vec<&str> {
    filter.names().iter().map(|name| name.as_ref()).collect()
}

#[test]
fn an_expanded_set_holds_relative_paths_once() {
    let mut set = ExpandedSet::new();
    assert!(set.is_empty());
    assert_eq!(set.len(), 0);
    assert_eq!(set, ExpandedSet::default());
    let tests: Arc<Path> = Arc::from(Path::new("tests"));
    let power: Arc<Path> = Arc::from(Path::new(r"tests\전원 시험"));
    assert!(set.insert(Arc::clone(&tests)));
    assert!(!set.insert(Arc::clone(&tests)), "already expanded");
    assert!(set.insert(Arc::clone(&power)));
    assert_eq!(set.len(), 2);
    assert!(set.contains(Path::new("tests")));
    assert!(set.contains(Path::new(r"tests\전원 시험")));
    // A folder and the folder inside it are two keys; a key is the whole relative path.
    assert!(!set.contains(Path::new("전원 시험")));
    assert!(!set.contains(Path::new("drafts")));
    assert!(set.remove(Path::new("tests")));
    assert!(!set.remove(Path::new("tests")), "already collapsed");
    assert!(!set.contains(Path::new("tests")));
    assert!(set.contains(Path::new(r"tests\전원 시험")));
    assert_eq!(set.len(), 1);
}

#[test]
fn expanded_sets_are_equal_when_they_hold_the_same_paths() {
    let mut first = ExpandedSet::new();
    first.insert(Arc::from(Path::new("a")));
    first.insert(Arc::from(Path::new("b")));
    let mut second = ExpandedSet::new();
    second.insert(Arc::from(Path::new("b")));
    second.insert(Arc::from(Path::new("a")));
    assert_eq!(first, second);
    let copy = first.clone();
    first.remove(Path::new("a"));
    assert_ne!(first, copy, "a clone is its own value");
}

#[test]
fn a_tag_filter_splits_the_text_at_white_space_and_keeps_each_name_as_written() {
    assert_eq!(names(&TagFilter::new("smoke")), ["smoke"]);
    assert_eq!(names(&TagFilter::new("smoke power")), ["smoke", "power"]);
    // Runs of spaces, leading and trailing spaces, tabs and the full-width space split too.
    assert_eq!(
        names(&TagFilter::new("  smoke   power ")),
        ["smoke", "power"]
    );
    assert_eq!(names(&TagFilter::new("smoke\tpower")), ["smoke", "power"]);
    assert_eq!(
        names(&TagFilter::new("smoke\u{3000}power")),
        ["smoke", "power"]
    );
    // Tag names are case-sensitive and kept as written, in order, repeats included.
    assert_eq!(names(&TagFilter::new("Smoke smoke")), ["Smoke", "smoke"]);
    assert_eq!(names(&TagFilter::new("power smoke")), ["power", "smoke"]);
    assert_eq!(names(&TagFilter::new("can can")), ["can", "can"]);
    // A word that is no tag name is still a name to compare (it matches nothing).
    assert_eq!(names(&TagFilter::new("스모크")), ["스모크"]);
}

#[test]
fn a_text_of_only_white_space_is_the_empty_filter() {
    for text in ["", " ", "\t", "\u{3000}", "  \t  "] {
        let filter = TagFilter::new(text);
        assert!(filter.is_empty(), "{text:?}");
        assert!(filter.names().is_empty(), "{text:?}");
        assert_eq!(filter, TagFilter::default(), "{text:?}");
    }
    assert!(!TagFilter::new("smoke").is_empty());
}

#[test]
fn two_filters_are_equal_when_they_name_the_same_tags_in_order() {
    assert_eq!(
        TagFilter::new("smoke  power"),
        TagFilter::new(" smoke power ")
    );
    assert_ne!(TagFilter::new("smoke power"), TagFilter::new("power smoke"));
    assert_ne!(TagFilter::new("smoke"), TagFilter::new("Smoke"));
}
