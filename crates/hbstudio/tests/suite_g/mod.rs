//! Package SUITE-G (ADR 0058; `hbs_view_run.md`, `hbs_runs.md` and `hbs_view_results.md`, P2-C)
//! through the assembly: the run settings choose a run suite of the project, and its start
//! reaches the real `hbs.exe` and `hbs-sim.exe` through the control `Start` with the suite and
//! its one run input digest; the engine runs it as `hbs run --suite` does. The test runs under
//! the bounded supervisor and waits for the models' events, never sleeps.
//!
//! The project is the example (`support::engine::install`) with a suite of its own in
//! `suites/`: a scope file that sets the supply, then `pair_b.hbt` (its tag `pair`), whose test
//! fails, then `pair_a.hbt`; the suite stops on a failure, so `pair_a.hbt`'s test does not run.
use crate::fx_start::{
    confirm, ended, launch, listed, same_record, settings, supervised, update, watch,
};
use crate::support::ScratchApp;
use gpui::TestAppContext;
use hbs_runs::{EndCause, RunScope};
use hbs_view_run::ConfirmState;

const PAIR_A: &str = "tests/pair_a.hbt";
const SUITE: &str = "suites/pair.suite.toml";
const SUITE_TEXT: &str = "schema = 1\nname = \"pair\"\nscope = \"pair_scope.hbt\"\nstop_on = [\"fail\"]\n\n[[entry]]\nfile = \"../tests/pair_b.hbt\"\ntags = [\"pair\"]\n\n[[entry]]\nfile = \"../tests/pair_a.hbt\"\n";
const SCOPE_TEXT: &str = "uses supply main\n\nsetup\n  main.set voltage=$dut.rail.vbat.nominal limit=2A\n\nteardown\n  main.off\n";

/// Acceptance (실행 설정의 「무엇을」, 엔진 제어의 묶음 시작, 결과의 항목별 묶음): in the settings of
/// `pair_a.hbt` the person chooses the suite `pair`; its entries become the run's files, each
/// whole, and the start is one run of the suite: the engine accepts its start (the suite, the
/// entries in entry order, no selection, the suite's run input digest), stops the suite after
/// `pair_b.hbt`'s failed test and leaves `pair_a.hbt`'s test `미평가(묶음 중단)`, and the record is
/// the one of `hbs run --suite suites/pair.suite.toml --dut duts/ecu_a.dut.toml` (header
/// masked); the run exits 1. The panel names the suite. The slips: the active tab's file run
/// instead of the suite, two runs for two entries, a digest the engine refuses
/// (`digest_mismatch`), a selection it refuses (`suite_selection`), entries it refuses
/// (`suite_entries`), a record other than the command line's.
#[gpui::test]
async fn a_suite_chosen_in_the_settings_is_the_command_lines_suite_run(cx: &mut TestAppContext) {
    if supervised("suite_g::a_suite_chosen_in_the_settings_is_the_command_lines_suite_run") {
        return;
    }
    let scratch = ScratchApp::new("suite-g-run");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch, PAIR_A);
    scratch.write(&scratch.project_path(SUITE), SUITE_TEXT.as_bytes());
    scratch.write(
        &scratch.project_path("suites/pair_scope.hbt"),
        SCOPE_TEXT.as_bytes(),
    );
    let project = h.read(|a, _| a.models().project().clone());
    h.cx.update(|cx| project.update(cx, |p, cx| p.rescan(cx)))
        .unwrap_or_else(|error| panic!("rescan: {error:?}"));
    h.settle();
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_suite(Some(listed(&scratch, SUITE)), cx)
    })
    .unwrap_or_else(|error| panic!("{}", error.text(hbs_ui::UiLanguage::English)));
    let frame = h.cx.read(|cx| view.read(cx).frame());
    let resolved = |relative: &str| {
        std::sync::Arc::<std::path::Path>::from(
            std::path::absolute(scratch.project_path(relative)).unwrap(),
        )
    };
    assert_eq!(
        &*frame.chosen_files,
        [resolved("tests/pair_b.hbt"), resolved(PAIR_A)]
    );
    assert_eq!(frame.scope, Some(RunScope::File));
    assert_eq!(frame.confirm, Some(ConfirmState::Run));
    let (runs, session) = watch(&mut h);
    confirm(&mut h, &view);
    let run = ended(&mut h, &runs, &session, 1).await.remove(0);
    let outcome = run.outcome.as_ref().unwrap();
    assert_eq!(outcome.cause, EndCause::Finished, "{outcome:?}");
    assert_eq!(
        outcome.exit_code(),
        Some(1),
        "a suite's stop is no end of the run"
    );
    let suite = run.choices.suite.as_ref().expect("the run is the suite's");
    assert_eq!(&*suite.name, "pair");
    let results = outcome.results.as_ref().unwrap();
    let ran: Vec<(&str, hbs_schema::Verdict)> = results
        .result()
        .tests
        .iter()
        .map(|test| (test.title.as_str(), test.verdict))
        .collect();
    assert_eq!(ran, [("Ignition still open", hbs_schema::Verdict::Fail)]);
    let unrun: Vec<&str> = results
        .result()
        .not_run
        .iter()
        .filter(|test| hbs_runs::left_by_suite_stop(test))
        .map(|test| test.title.as_str())
        .collect();
    assert_eq!(unrun, ["Supply on"]);
    let cli = crate::fx_start::command_line(
        &scratch,
        &["--suite", SUITE, "--dut", "duts/ecu_a.dut.toml"],
        "cli",
    );
    same_record(&run, &cli);
    let panel = h.read(|a, _| a.run_panel().unwrap());
    let head = h.cx.read(|cx| panel.read(cx).frame().suite);
    assert_eq!(head.as_deref(), Some("실행 묶음 · pair"));
    drop(h);
    scratch.finish();
}
