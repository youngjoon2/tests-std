//! Package UXR-W3K (contract change UXR-C4, `ux.md` 7.2 「판정 행에서 연다」): the record walk's
//! point of a record event and of a line, where `여기서 기록 걷기` opens the walk.
use super::*;
use hbs_runs::debug::RecordedPlace;
use hbs_runs::fixtures;

/// The hand record of six tests (`MIXED_RECORD`): the point of the verdict event 5 (`Fails`,
/// line 7) is found by its number and by its line; a test's line is its entry, never the leave
/// boundary of the same line; the stop event (14), which the walk does not stand at, and a line
/// no event names have no point. Catches a search by position instead of by number (the points
/// skip the events the walk does not stand at), a line found at a boundary, and an event or line
/// answered with a neighbour.
#[test]
fn a_walk_finds_the_point_of_an_event_and_of_a_line() {
    let root = hbs_testkit::scratch_dir("runs-uxr-w3k");
    let folder = root.join("20260101T000000Z-00000001");
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), fixtures::MIXED_RECORD).unwrap_or_else(|e| panic!("{e}"));
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let walk = record
        .recorded_walk()
        .unwrap_or_else(|| panic!("the record has no walk"));
    let at = |index: Option<usize>| index.map(|i| walk.points()[i].clone());

    let verdict = at(walk.index_of_event(5)).unwrap_or_else(|| panic!("no point of event 5"));
    assert_eq!(verdict.number, 5);
    assert_eq!(verdict.place, RecordedPlace::Line);
    let step = verdict
        .step
        .clone()
        .unwrap_or_else(|| panic!("the verdict has no line"));
    assert_eq!(step.line, 7);
    assert_eq!(walk.index_at_step(&step), walk.index_of_event(5));

    // `Fails`' test line: its entry (event 4), not its leave (event 6) at the same line.
    let mut test = step.clone();
    test.line = 6;
    let entry = at(walk.index_at_step(&test)).unwrap_or_else(|| panic!("no point of line 6"));
    assert_eq!((entry.number, entry.place), (4, RecordedPlace::ScopeStart));

    assert_eq!(walk.index_of_event(14), None, "the stop is no point");
    assert_eq!(walk.index_of_event(99), None);
    let mut nowhere = step;
    nowhere.line = 8;
    assert_eq!(walk.index_at_step(&nowhere), None);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
