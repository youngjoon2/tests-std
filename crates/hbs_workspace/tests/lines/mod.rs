//! The lines of contract 27 row a2, part 1b of the contract (package S2-G3b): the id-keeping
//! line move of the documents service (`moves`, `hbs_workspace.md` 27.17) and the line-length
//! limit of opening and reloading (`limit`, 27.18). The case lists are 27.24, "줄 옮기기" and
//! "줄 길이의 한도". Every document is a real file at the Hangul and space path of
//! `FILE_NAMES` in a scratch folder (WU-4).

mod limit;
mod moves;

use hbs_text::LineId;
use hbs_workspace::DocumentSnapshot;

/// The ids of the lines of a snapshot, in line order.
pub fn ids(snapshot: &DocumentSnapshot) -> Vec<LineId> {
    snapshot.text.lines().iter().map(|line| line.id).collect()
}
