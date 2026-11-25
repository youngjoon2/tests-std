//! The palette commands package FX-RES adds (judgment 97; FR-UXB-33, FR-UXB-34, FR-UXB-35,
//! FR-GAP-10 (1)): the results panel's new buttons. Each is listed disabled with the reason its
//! button gives while it cannot run, and runs what the button runs (`ResultsView::perform`).
//!
//! The table is the assembly's own (`assembly_commands.rs` names this file): `lib.rs` is not
//! FX-RES's to change, so it is not exported as `COMMANDS_WAVE2` is.

/// The record walk's [처음으로] and [한 걸음 뒤로].
pub(crate) const COMMAND_RESULTS_START: &str = "hbstudio.results.start";
pub(crate) const COMMAND_RESULTS_STEP_BACK: &str = "hbstudio.results.step_back";
/// [실패만 보기] on and off, [이전 실패] and [다음 실패].
pub(crate) const COMMAND_RESULTS_FAILURES_ONLY: &str = "hbstudio.results.failures_only";
pub(crate) const COMMAND_RESULTS_PREVIOUS_FAILURE: &str = "hbstudio.results.previous_failure";
pub(crate) const COMMAND_RESULTS_NEXT_FAILURE: &str = "hbstudio.results.next_failure";
/// The export of the selected record (OD-7.1 widened: the command line stays, the results
/// screen is added).
pub(crate) const COMMAND_RESULTS_EXPORT_JUNIT: &str = "hbstudio.results.export_junit";
pub(crate) const COMMAND_RESULTS_EXPORT_CSV: &str = "hbstudio.results.export_csv";

/// The commands of FX-RES, registered after `COMMANDS_WAVE2`.
pub(crate) const COMMANDS_WAVE3: [(&str, hbs_ui::UiPhrase); 7] = [
    (
        COMMAND_RESULTS_START,
        hbs_ui::UiPhrase::new("Results: Go to start of record", "결과: 기록 처음으로"),
    ),
    (
        COMMAND_RESULTS_STEP_BACK,
        hbs_ui::UiPhrase::new(
            "Results: Record walk Step Back",
            "결과: 기록 걷기 한 걸음 뒤로",
        ),
    ),
    (
        COMMAND_RESULTS_FAILURES_ONLY,
        hbs_ui::UiPhrase::new(
            "Results: Show failures only or all rows",
            "결과: 실패만 보기 켜고 끄기",
        ),
    ),
    (
        COMMAND_RESULTS_PREVIOUS_FAILURE,
        // Not the words of the reason `앞의 실패` / `Previous failure` (FX-UI3).
        hbs_ui::UiPhrase::new("Results: Previous failure row", "결과: 이전 실패"),
    ),
    (
        COMMAND_RESULTS_NEXT_FAILURE,
        hbs_ui::UiPhrase::new("Results: Next failure row", "결과: 다음 실패"),
    ),
    (
        COMMAND_RESULTS_EXPORT_JUNIT,
        hbs_ui::UiPhrase::new(
            "Results: Export selected record as JUnit XML",
            "결과: 선택한 기록을 JUnit XML로 내보내기",
        ),
    ),
    (
        COMMAND_RESULTS_EXPORT_CSV,
        hbs_ui::UiPhrase::new(
            "Results: Export selected record as CSV",
            "결과: 선택한 기록을 CSV로 내보내기",
        ),
    ),
];
