//! The palette command package FX-PRJ adds (FR-UXA-45, FR-GAP-19; judgment 96 wave 3): the
//! project check of the problems panel. It runs what the panel's button runs
//! (`ProblemsView::check_project`) with the panel brought forward; a refusal is the panel's line
//! and a notice with the same reason.
//!
//! The table is the assembly's own (`assembly_commands.rs` names this file): `lib.rs` is not
//! FX-PRJ's to change, so it is not exported as `COMMANDS_WAVE2` is.

/// Brings the problems panel forward and checks every test file of the project.
pub(crate) const COMMAND_PROBLEMS_CHECK_PROJECT: &str = "hbstudio.problems.check_project";

/// The commands of FX-PRJ.
pub(crate) const COMMANDS_PRJ: [(&str, hbs_ui::UiPhrase); 1] = [(
    COMMAND_PROBLEMS_CHECK_PROJECT,
    hbs_ui::UiPhrase::new("Problems: Check project", "문제: 프로젝트 검사"),
)];
