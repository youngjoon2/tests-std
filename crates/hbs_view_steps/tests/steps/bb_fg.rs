//! BB-X-7 (FR judgment 「BB-X」; `hbs_view_steps.md`, the chosen card): the words of the chosen
//! card beside the move buttons come from the index of this file's cards made with them, not
//! from a walk of the document's cards in each render.

use super::{only, open, publish, wait};
use hbs_plan::ProjectedKind;

const SECOND: u64 = 1_000_000_000;

/// Catches a render that looks the chosen card up by walking the cards for the first with its
/// line (BB-X-7): a cost that grows with the document's cards when a card at its end is chosen,
/// and the first card with that line id whatever its file. Here a card a call brought in from
/// another file (file 1, whose line ids count from 1 as this file's do) stands before `Mine`
/// with `Mine`'s line id. Choosing `Mine` names `Mine`; the walk named `카드: Other`.
#[gpui::test]
fn the_chosen_card_is_named_by_the_index_of_this_files_cards(cx: &mut gpui::TestAppContext) {
    let mut h = open(
        cx,
        b"test Cards\n  step First\n    wait 1 s\n  step Mine\n    wait 2 s\n",
    );
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    let step = |line: &hbs_text::Line, title: &str, parts| {
        let mut part = wait(line, 0);
        part.kind = ProjectedKind::Step {
            title: Some(title.into()),
            slot: None,
            parts,
        };
        part
    };
    let mut other = step(&lines[3], "Other", vec![]);
    other.source.file = 1;
    publish(
        &mut h,
        only(vec![
            step(&lines[1], "First", vec![wait(&lines[2], SECOND)]),
            other,
            step(&lines[3], "Mine", vec![wait(&lines[4], 2 * SECOND)]),
        ]),
    );
    let mine = lines[3].id;
    assert!(
        h.update(|view, window, cx| view.select_line(mine, window, cx))
            .is_ok()
    );
    h.draw();
    assert_eq!(h.frame(|view, cx| view.frame(cx).card), Some(mine));
    assert!(h.cx.debug_bounds("text:Mine").is_some(), "Mine");
    assert!(
        h.cx.debug_bounds("text:카드: Other").is_none(),
        "카드: Other"
    );
    h.finish();
}
