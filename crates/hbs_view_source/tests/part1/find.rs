//! Find and replace (`hbs_view_source.md` 3.4; the case list of 8, "찾기"): the matching rule
//! over hand-written texts, the bar before and after an answer, the bound of one answer, late
//! answers, replace one and replace all.
//!
//! The query is typed into the bar's query field after `ctrl-a`, which selects the word the bar
//! was opened with; `alt-c` turns case on. The ranges are the matches the frame painted: the
//! texts are short, so every match is painted.

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::{EditorError, FIND_MATCHES_MAX, FindStatus};
use hbs_view_source::SourceNotice;

use super::{keys, notices, open_focused, paint_now, record_view};
use crate::support::SourceHarness;

/// Opens the bar, types `query` into the query field, turns case on when asked, and lets the
/// search answer.
fn search(harness: &mut SourceHarness, query: &str, case_sensitive: bool) {
    keys(harness, "ctrl-f ctrl-a");
    harness.ui.type_text(query);
    if case_sensitive {
        keys(harness, "alt-c");
    }
    harness.ui.draw();
}

/// The matches painted in the last frame, as `(start, end)` byte offsets.
fn painted(harness: &mut SourceHarness) -> Vec<(usize, usize)> {
    harness
        .frame()
        .editor()
        .matches
        .iter()
        .map(|found| (found.range.start, found.range.end))
        .collect()
}

/// From the query field of a bar opened with `ctrl-f`: the replace row on, which puts focus
/// on the replacement field (`hbs_ui.md` 46.11), then the replacement typed.
fn type_replacement(harness: &mut SourceHarness, replacement: &str) {
    keys(harness, "ctrl-h");
    harness.ui.type_text(replacement);
}

/// One case of the matching rule: text, query, whether case matters, the byte ranges.
struct Case {
    name: &'static str,
    text: &'static str,
    query: &'static str,
    case_sensitive: bool,
    ranges: &'static [(usize, usize)],
}

const CASES: &[Case] = &[
    Case {
        name: "Hangul",
        text: "전원 켜기 전원\n",
        query: "전원",
        case_sensitive: false,
        ranges: &[(0, 6), (14, 20)],
    },
    Case {
        name: "i finds i and I, not İ (two scalars in lower case) and not ı",
        text: "İi Iı\n",
        query: "i",
        case_sensitive: false,
        ranges: &[(2, 3), (4, 5)],
    },
    Case {
        name: "İ compares as itself",
        text: "İi Iı\n",
        query: "İ",
        case_sensitive: false,
        ranges: &[(0, 2)],
    },
    Case {
        name: "case does not matter",
        text: "Ab ab AB\n",
        query: "ab",
        case_sensitive: false,
        ranges: &[(0, 2), (3, 5), (6, 8)],
    },
    Case {
        name: "case matters",
        text: "Ab ab AB\n",
        query: "ab",
        case_sensitive: true,
        ranges: &[(3, 5)],
    },
    Case {
        name: "outside the basic plane",
        text: "😀a😀A\n",
        query: "😀a",
        case_sensitive: false,
        ranges: &[(0, 5), (5, 10)],
    },
    Case {
        name: "outside the basic plane, case matters",
        text: "😀a😀A\n",
        query: "😀a",
        case_sensitive: true,
        ranges: &[(0, 5)],
    },
    Case {
        name: "a capital letter outside the basic plane lower-cases to one scalar",
        text: "\u{10400}\u{10428}\n",
        query: "\u{10428}",
        case_sensitive: false,
        ranges: &[(0, 4), (4, 8)],
    },
    Case {
        name: "outside the basic plane, its case matters",
        text: "\u{10400}\u{10428}\n",
        query: "\u{10428}",
        case_sensitive: true,
        ranges: &[(4, 8)],
    },
    Case {
        name: "the byte order mark is not searched",
        text: "\u{feff}a\u{feff}b\n",
        query: "\u{feff}",
        case_sensitive: false,
        ranges: &[(4, 7)],
    },
    Case {
        name: "matches do not overlap",
        text: "aaa\n",
        query: "aa",
        case_sensitive: false,
        ranges: &[(0, 2)],
    },
    Case {
        name: "the next match starts at the end of the one before",
        text: "aaaa\n",
        query: "aa",
        case_sensitive: false,
        ranges: &[(0, 2), (2, 4)],
    },
    Case {
        name: "a match that starts inside a partial one",
        text: "abababx\n",
        query: "ababx",
        case_sensitive: false,
        ranges: &[(2, 7)],
    },
    Case {
        name: "no match",
        text: "abc\n",
        query: "x",
        case_sensitive: false,
        ranges: &[],
    },
];

fn replay(case: &Case) -> Result<(), String> {
    let mut app = TestAppContext::single();
    let mut harness = open_focused(&mut app, "vs-part1-find", case.text.as_bytes());
    search(&mut harness, case.query, case.case_sensitive);
    let ranges = painted(&mut harness);
    if ranges != case.ranges {
        return Err(format!(
            "{}: ranges {ranges:?}, expected {:?}",
            case.name, case.ranges
        ));
    }
    let status = harness.frame().editor().find_status;
    let expected = if case.ranges.is_empty() {
        FindStatus::NoMatch
    } else {
        FindStatus::Matches {
            active: 0,
            total: case.ranges.len(),
            complete: true,
        }
    };
    if status != expected {
        return Err(format!(
            "{}: status {status:?}, expected {expected:?}",
            case.name
        ));
    }
    harness.finish();
    Ok(())
}

#[test]
fn the_matching_rule_gives_the_hand_written_ranges() {
    let failures: Vec<String> = CASES.iter().filter_map(|case| replay(case).err()).collect();
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        CASES.len(),
        failures.join("\n")
    );
}

/// Before the answer the bar says `찾는 중`; after it, the count (`hbs_ui.md` 46.11).
#[gpui::test]
fn the_bar_searches_until_the_answer_and_then_counts(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-searching", b"ab ab\n");
    // `ctrl-f` opens the bar with the word at the caret; the search has not run.
    harness.ui.press("ctrl-f");
    paint_now(&mut harness);
    assert_eq!(harness.frame().editor().find_status, FindStatus::Searching);
    harness.ui.draw();
    assert_eq!(
        harness.frame().editor().find_status,
        FindStatus::Matches {
            active: 0,
            total: 2,
            complete: true
        }
    );
    assert_eq!(painted(&mut harness), [(0, 2), (3, 5)]);
    harness.finish();
}

/// The answer that was for the text before a change elsewhere changes nothing: the bar shows
/// the answer for the text now (no match), not the two matches of the text before.
#[gpui::test]
fn an_answer_for_an_older_text_changes_nothing(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-late", b"ab ab\n");
    harness.ui.press("ctrl-f");
    harness.edit_outside(&[Patch {
        range: ByteRange { start: 0, end: 5 },
        text: "xy".to_owned(),
    }]);
    harness.ui.draw();
    assert_eq!(harness.frame().editor().find_status, FindStatus::NoMatch);
    let painted = painted(&mut harness);
    assert!(painted.is_empty(), "painted matches: {painted:?}");
    harness.finish();
}

/// More matches than one answer carries: the first `FIND_MATCHES_MAX` and a lower bound.
#[gpui::test]
fn more_matches_than_one_answer_carries_count_as_a_lower_bound(cx: &mut TestAppContext) {
    let text = "a\n".repeat(FIND_MATCHES_MAX + 5);
    let mut harness = open_focused(cx, "vs-part1-bound", text.as_bytes());
    search(&mut harness, "a", false);
    assert_eq!(
        harness.frame().editor().find_status,
        FindStatus::Matches {
            active: 0,
            total: FIND_MATCHES_MAX,
            complete: false
        }
    );
    harness.finish();
}

/// Replace one and replace all are one history step each and give the hand-written bytes.
#[gpui::test]
fn replace_one_and_replace_all_are_one_step_each(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-replace", b"ab ab\n");
    let recorder = record_view(&mut harness);
    search(&mut harness, "ab", false);
    type_replacement(&mut harness, "x");
    // `enter` in the replacement field replaces the active match, the first one.
    keys(&mut harness, "enter");
    assert_eq!(harness.save(), b"x ab\n");
    // `ctrl-enter` replaces every match of the text now.
    keys(&mut harness, "ctrl-enter");
    assert_eq!(harness.save(), b"x x\n");
    // Focus back on the text; each undo takes one replace back.
    keys(&mut harness, "tab ctrl-z");
    assert_eq!(harness.save(), b"x ab\n");
    keys(&mut harness, "ctrl-z");
    assert_eq!(harness.save(), b"ab ab\n");
    let notices = notices(&recorder);
    assert!(notices.is_empty(), "notices: {notices:?}");
    harness.finish();
}

/// Replace all replaces every match, also beyond what one find answer carries, as one step.
#[gpui::test]
fn replace_all_replaces_more_matches_than_one_answer_carries(cx: &mut TestAppContext) {
    let count = FIND_MATCHES_MAX + 5;
    let text = "a\n".repeat(count);
    let mut harness = open_focused(cx, "vs-part1-replace-all", text.as_bytes());
    search(&mut harness, "a", false);
    type_replacement(&mut harness, "b");
    keys(&mut harness, "ctrl-enter");
    let replaced = harness.save();
    // Counted, not printed: the bytes are 20 010 long.
    let left = replaced.chunks(2).filter(|line| *line == b"a\n").count();
    assert!(
        replaced == "b\n".repeat(count).as_bytes(),
        "{left} lines of `a` left, {} bytes",
        replaced.len()
    );
    keys(&mut harness, "tab ctrl-z");
    assert!(
        harness.save() == text.as_bytes(),
        "one undo did not restore the text"
    );
    harness.finish();
}

/// The text changed elsewhere while replace all was finding its matches: the widget refuses
/// the edit as stale, nothing changes but the change made elsewhere, and the view reports it.
#[gpui::test]
fn replace_all_for_a_text_that_changed_meanwhile_is_a_notice(cx: &mut TestAppContext) {
    let mut harness = open_focused(cx, "vs-part1-stale", b"ab ab\n");
    let recorder = record_view(&mut harness);
    search(&mut harness, "ab", false);
    type_replacement(&mut harness, "x");
    harness.ui.press("ctrl-enter");
    harness.edit_outside(&[Patch {
        range: ByteRange { start: 6, end: 6 },
        text: "z".to_owned(),
    }]);
    harness.ui.draw();
    assert_eq!(
        notices(&recorder),
        [SourceNotice::Rejected(EditorError::Stale)]
    );
    assert_eq!(harness.save(), b"ab ab\nz");
    harness.finish();
}
