//! One test per function of the explorer that contract 49 row c1 delivers working
//! (`hbs_view_explorer.md` 49.9), the copy tests of the fixed strings and their evidence
//! (S2-CG plan G-3).
//!
//! Only what stays true when package S2-G5 fills the stubs is tested here (plan G-16,
//! decisions 9): no test looks at a stage stub.

mod source;
mod strings;
mod values;
mod view;

/// The contract document, read by the evidence tests.
const DOC: &str = include_str!("../../../../docs/interfaces/hbs_view_explorer.md");
/// The screen specification, read by the evidence tests.
const UX: &str = include_str!("../../../../docs/spec/ux.md");
