//! Part 2 of the source view and the outline panel (package S2-G9; `hbs_view_source.md` 9 and
//! its case list in 9.11).
//!
//! The analyses are the real service's (the scenario's files over the real workspace
//! services, `support::scenario`) or the hand-built ones of
//! `hbs_workspace::fixtures::analysis_example()`, moved onto an opened document of the same
//! text and emitted from the analysis entity's update (`given`). Nothing here asserts the
//! state of the registry and bench layers of a real analysis (plan 10.2: package S2-G11
//! changes them), and nothing names the stage variant of `LayerReason`.
//!
//! - `scenario`: the two cases of `scenario_cases()`, step by step.
//! - `strip`: the strip of each variant of the example, before the first analysis, after
//!   typing, and for an analysis whose registry generation is not the current one.
//! - `decorations`: token colours, mark styles and words, marks with one start, decorations
//!   for a text the widget no longer holds, the indent unit.
//! - `completion`, `quick_fix`, `outline`, `reveal`, `caret`: the rest of the case list.
//! - `carried`: the cases carried over from package S2-G2 (S2-CG decisions 15): the two
//!   branches of a reload, a composition started over several lines, a reveal while
//!   composing.

mod caret;
mod carried;
mod completion;
mod decorations;
mod fx_gen_w2;
mod fx_ui1b;
mod given;
mod outline;
mod quick_fix;
mod reveal;
mod scenario;
mod strip;
