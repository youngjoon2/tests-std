//! Hand-made test values of contract 46 (S1-CG plan 4.1) and of contract 28's kit share
//! (S2-CG plan 5.4: `completion`).
//!
//! Compiled only with the feature `fixtures`. Only the crate's `tests\` folder and this
//! folder may name them (`tools\README.md`, "Fixture paths"); product code, the in-source
//! test modules and the gallery do not. Every expected value here is written by hand from
//! the rules of the plan, never produced by the code under test. Each file has one writer,
//! a row of a contract package; a later row adds a file (S2-CG plan 8.1).

pub mod cases;
pub mod completion;
pub mod keys;
pub mod picker;
pub mod rows;
pub mod text;

/// Where a key row of a hand-written key table comes from (S1-CG plan G-3). One type for the
/// editor's two tables (`keys`) and the picker's (`picker`), decision C1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// A row of one of the reference's "Windows 기본 키" tables (`docs/spec/zed-reference.md`
    /// 8.12 for the editor, 10.7 for the picker): the action as the row's first code span
    /// shows it (arguments left out) and the context exactly as written. `context: None` is
    /// the cell `없음` (a binding without context).
    Zed {
        action: &'static str,
        context: Option<&'static str>,
    },
    /// Our own key: the reference has no binding for it (`ux.md` 4.1, "우리가 정한 키", and
    /// `ux.md` 2.1.2 for the picker).
    Ours,
}
