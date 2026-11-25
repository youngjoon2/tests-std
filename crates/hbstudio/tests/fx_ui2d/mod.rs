//! Package FX-UI2d (judgment 96, 9): what the assembly adds for the results of a stopped run and
//! the rest of the run-side screens.
//!
//! - `palette`: the palette reaches the results panel's buttons (FR-GAP-17's rest, FX-UI1b's
//!   request 1): the deletion of the selected record and the record walk's [계속], Step Over,
//!   Step In, Step Out, [기록 끝으로] and [원본 줄], each off with its button's reason.
//!
//! The screens' own shares are tested in their crates (`hbs_view_results`, `hbs_view_run`,
//! `hbs_view_conversation`, `hbs_view_packs`, `hbs_view_bench`); the one-language device's
//! places are in `surface::one_language`.

mod palette;
