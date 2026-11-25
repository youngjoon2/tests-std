//! Package FX-AUTH (judgment 97, the owner's "authoring conveniences"), through the assembly,
//! windowless, in both screen languages:
//!
//! - `context_menu`: the right button, `shift-f10` and the menu key open one context menu with
//!   the clipboard items and the line's structure edit; what cannot be chosen is shown with
//!   `쓸 수 없음(이유)`; `escape` closes it and the focus stays in the source (FR-UXA-53).
//! - `value_form`: the command panel edits the values of a keyword line (`within`, `repeat`,
//!   `test`) with the planner's rules, one value's bytes at a time (FR-UXA-54).
//! - `skeleton`: `파일: 새 테스트` makes a test file that starts with the skeleton of one test
//!   (FR-UXA-58).
//! - `remembered`: the last DUT, bench and target choices of each project folder come back
//!   after a restart, marked `되살림`; a file gone is not restored and the reason is told; another
//!   folder has its own choices (FR-UXA-50, FR-GAP-21).
//!
//! The waits are `settle` and `draw` (`run_until_parked`); no sleep, no OS input.

mod context_menu;
mod remembered;
mod skeleton;
mod value_form;

use hbs_text::ByteRange;
use hbs_workspace::{DocumentId, NavTarget};

use crate::scenario::{main_handle, view};
use crate::support::AppHarness;

/// Selects `range` of the text of `id` (`reveal` of the range), in the main window.
fn select(h: &mut AppHarness, id: DocumentId, range: std::ops::Range<usize>) {
    let view = view(h, id);
    let target = NavTarget::Range {
        range: ByteRange {
            start: range.start,
            end: range.end,
        },
        revision: None,
    };
    let window = main_handle(h);
    let revealed = h.cx.update(|cx| {
        window.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.reveal(&target, window, cx))
        })
    });
    assert_eq!(revealed.unwrap(), Ok(()));
}

/// Writes the settings file with the screen language `code` (`en`, `ko`).
fn language(scratch: &crate::support::ScratchApp, code: &str) {
    scratch.write(
        &scratch.settings_file(),
        format!("language = '{code}'\n").as_bytes(),
    );
}
