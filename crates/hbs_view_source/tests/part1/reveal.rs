//! Reveal (`hbs_view_source.md` 3.7; the case list of 8, "드러내기"): the start, a line (after
//! its leading white space, or at the end of a line that is only white space), a range
//! (forward), and the targets that are gone.

use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_ui::editor::Selection;
use hbs_view_source::SourceNotice;
use hbs_workspace::NavTarget;

use super::{notices, record_view};
use crate::support::SourceHarness;

fn reveal(harness: &mut SourceHarness, target: &NavTarget) {
    let revealed = harness
        .ui
        .update(|view, window, cx| view.reveal(target, window, cx));
    assert_eq!(revealed, Ok(()), "reveal {target:?}");
    harness.ui.draw();
}

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

/// Bytes: the byte order mark 0..3, `a` 3, LF 4; `    b.on` 5..13, LF 13; tab, two spaces and
/// `c` 14..18, LF 18; three spaces 19..22, LF 22; the end 23.
const TEXT: &str = "\u{feff}a\n    b.on\n\t  c\n   \n";

#[gpui::test]
fn start_lines_and_ranges_place_the_caret_and_keep_the_focus(cx: &mut TestAppContext) {
    // Nothing has focus, and a reveal gives none (the shell and the assembly do).
    let mut harness = SourceHarness::open(cx, "vs-part1-reveal", TEXT.as_bytes());
    let recorder = record_view(&mut harness);
    let snapshot = harness.snapshot();
    let lines = snapshot.text.lines();
    reveal(
        &mut harness,
        &NavTarget::Range {
            range: range(23, 23),
            revision: None,
        },
    );
    assert_eq!(harness.frame().selection(), Selection::caret(23));
    let cases: [(NavTarget, Selection); 6] = [
        // The first caret place, after the byte order mark.
        (NavTarget::Start, Selection::caret(3)),
        // After four spaces.
        (NavTarget::Line(lines[1].id), Selection::caret(9)),
        // After a tab and two spaces.
        (NavTarget::Line(lines[2].id), Selection::caret(17)),
        // A line of spaces only: the end of its content.
        (NavTarget::Line(lines[3].id), Selection::caret(22)),
        (
            NavTarget::Range {
                range: range(5, 13),
                revision: None,
            },
            Selection {
                anchor: 5,
                head: 13,
            },
        ),
        (
            NavTarget::Range {
                range: range(14, 18),
                revision: Some(snapshot.revision),
            },
            Selection {
                anchor: 14,
                head: 18,
            },
        ),
    ];
    for (target, selection) in &cases {
        reveal(&mut harness, target);
        assert_eq!(harness.frame().selection(), *selection, "{target:?}");
    }
    let notices = notices(&recorder);
    assert!(notices.is_empty(), "notices: {notices:?}");
    assert!(!harness.ui.part_focused());
    harness.finish();
}

/// A line or range that is not in the text the view shows: the notice `TargetGone`, the caret
/// where it was, and `Ok(())`.
#[gpui::test]
fn a_target_that_is_not_in_the_text_is_gone_and_the_caret_stays(cx: &mut TestAppContext) {
    // Bytes: the byte order mark 0..3, `가` 3..6, CR 6, LF 7; `b` 8, LF 9; `c` 10, LF 11.
    let text = "\u{feff}가\r\nb\nc\n";
    let mut harness = SourceHarness::open(cx, "vs-part1-gone", text.as_bytes());
    let first = harness.snapshot();
    let removed = first.text.lines()[2].id;
    // `c` and its line go; the revision of the text before is another one now.
    let now = harness.edit_outside(&[Patch {
        range: range(10, 12),
        text: String::new(),
    }]);
    harness.ui.draw();
    reveal(
        &mut harness,
        &NavTarget::Range {
            range: range(8, 8),
            revision: Some(now.revision),
        },
    );
    let recorder = record_view(&mut harness);
    let gone = [
        // An end inside `가`.
        NavTarget::Range {
            range: range(4, 6),
            revision: None,
        },
        // An end between CR and LF.
        NavTarget::Range {
            range: range(3, 7),
            revision: None,
        },
        // An end inside the byte order mark.
        NavTarget::Range {
            range: range(1, 3),
            revision: None,
        },
        // Reversed.
        NavTarget::Range {
            range: range(9, 8),
            revision: None,
        },
        // Past the end.
        NavTarget::Range {
            range: range(3, 11),
            revision: None,
        },
        // Measured in another revision.
        NavTarget::Range {
            range: range(3, 6),
            revision: Some(first.revision),
        },
        // A line that is no longer there.
        NavTarget::Line(removed),
    ];
    for target in &gone {
        reveal(&mut harness, target);
        assert_eq!(notices(&recorder), [SourceNotice::TargetGone], "{target:?}");
        assert_eq!(
            harness.frame().selection(),
            Selection::caret(8),
            "{target:?}"
        );
    }
    harness.finish();
}
