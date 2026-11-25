//! Package FX-UI1b (judgments 96 and 99, wave 2): the rest of the authoring screens' failure
//! modes that the full review FR and the generality review GEN found, each reproduced through
//! the assembly, windowless.
//!
//! - `views`: editor commands and places of the text reach the source a subview hides
//!   (FR-UXA-16), `보기: 원문` leads back from a read-only view (FR-UXA-17), a refused row of
//!   the converted view leads to its source line (FR-UXA-57).
//! - `author`: the structure editor's reasons (FR-UXA-26), [다음] on a list (FR-UXA-21), an
//!   editor asked for during the analysis (FR-ALL-25).
//! - `files`: an already open file keeps its caret (FR-UXA-47), a test file name in other
//!   letter case is told (FR-UXA-48).
//! - `palette`: the new rows: panels, choices, the bench panel's buttons, the conversation,
//!   recent folders (FR-UXA-56, FR-GAP-17, FR-UXA-36, FR-GAP-16), `문서 정리` (FR-GAP-11), and
//!   a new document's extension (FR-UXA-58).
//! - `fields`: the DUT profile's field view says why a row or a button cannot act
//!   (FR-UXA-18) and keeps its rows and chosen field over a write (FR-UXA-42).
//! - `welcome`: the welcome actions drawn disabled with their reason (FR-UXA-18).
//! - `chrome`: the palette's keys (FR-UXA-27, FR-ALL-22, FR-UXB-29), the menu's disabled
//!   entry (FR-UXA-18), the safety button's reason (FX-UI2 request 4), the bench's state label
//!   (FR-UXA-24), the window title (FR-UXA-40).
//!
//! The waits are `settle` and `draw` (`run_until_parked`); no sleep, no OS input.

mod author;
mod chrome;
mod fields;
mod files;
mod palette;
mod views;
mod welcome;

use hbs_shell::SubviewId;
use hbs_workspace::DocumentId;

use crate::scenario::shell;
use crate::support::AppHarness;

/// The active subview of the tab of `id`.
fn subview_of(h: &AppHarness, id: DocumentId) -> Option<SubviewId> {
    let shell = shell(h);
    h.read(|a, cx| {
        let tab = a.tab_of(id).unwrap();
        shell.read(cx).subview(&tab)
    })
}

/// The source subview's id (`hbstudio::SUBVIEW_SOURCE`).
fn source() -> SubviewId {
    SubviewId::new(hbstudio::SUBVIEW_SOURCE).unwrap()
}
