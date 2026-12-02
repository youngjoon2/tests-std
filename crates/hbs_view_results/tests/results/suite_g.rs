//! Package SUITE-G (ADR 0058; `hbs_view_results.md` and `hbs_runs.md`, P2-C): the results of a
//! run suite grouped by entry. The hand records are `fixtures/s11/suites/nightly.run.jsonl` (its
//! masked header given a run, a start and the entries' paths) and
//! `fixtures/s11/suites/setup_failed.run.jsonl`, each put in a run folder and opened from disk.
use super::fx_ui2e::{open_record, record_folder};
use super::*;
use hbs_ui::icons::Icon;

/// The nightly hand record as a run folder holds it: its masked header given a run, a start time
/// and the paths of the suite, its scope and its entries (the paths `hbs run` writes from the
/// project root).
const NIGHTLY: &str = include_str!("../../../../fixtures/s11/suites/nightly.opened.run.jsonl");
const SETUP_FAILED: &str = include_str!("../../../../fixtures/s11/suites/setup_failed.run.jsonl");

/// Every row of the shown record, in order, with its depth and icon: the tree draws only what
/// fits, so the rows are paged through.
fn rows(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<(String, u16, Icon)> {
    v.update(|w, cx| view.read(cx).focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("home");
    draw(v);
    let mut rows: Vec<(usize, String, u16, Icon)> = Vec::new();
    let mut stalled = 0;
    for _ in 0..100 {
        let before = rows.len();
        let drawn = v.update(|_, cx| view.read(cx).frame().visible_rows);
        for row in drawn.iter() {
            if !rows.iter().any(|(index, ..)| *index == row.index) {
                rows.push((
                    row.index,
                    row.label.as_deref().unwrap_or_default().to_owned(),
                    row.depth,
                    row.icon.unwrap_or(Icon::Info),
                ));
            }
        }
        stalled = if rows.len() == before { stalled + 1 } else { 0 };
        if stalled >= 3 {
            break;
        }
        v.simulate_keystrokes("pagedown");
        draw(v);
        draw(v);
    }
    rows.sort_by_key(|(index, ..)| *index);
    rows.into_iter()
        .map(|(_, label, depth, icon)| (label, depth, icon))
        .collect()
}

/// The place of the first row whose words end with `end`, with the row.
fn ending<'r>(rows: &'r [(String, u16, Icon)], end: &str) -> (usize, &'r (String, u16, Icon)) {
    rows.iter()
        .enumerate()
        .find(|(_, (label, ..))| label.ends_with(end))
        .unwrap_or_else(|| panic!("no row ending {end}: {rows:#?}"))
}

/// The place of the first row whose words start with `start`, with the row.
fn find<'r>(rows: &'r [(String, u16, Icon)], start: &str) -> (usize, &'r (String, u16, Icon)) {
    rows.iter()
        .enumerate()
        .find(|(_, (label, ..))| label.starts_with(start))
        .unwrap_or_else(|| panic!("no row {start}: {rows:#?}"))
}

/// Acceptance (항목별 묶음, 묶음 중단): the nightly suite's rows are its scope's setup, then a
/// group per entry headed by the entry's file with its tests below it, then its scope's teardown.
/// The first test failed and stopped the suite: its row is followed by `묶음 중단 · 실패`
/// (`Warning`, with where and when), and the second entry's test is `미평가(묶음 중단)` (`Info`)
/// under its own file. The details name the suite and its stop policy. Both languages. Catches:
/// the entries' tests in one flat list (no group), the stop's row missing or before its test, the
/// unrun test under the first entry, the suite's setup and teardown rows dropped.
#[gpui::test]
fn a_suites_results_are_grouped_by_entry_and_say_its_stop(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-suite");
    let folder = record_folder(&root, "00000011", NIGHTLY);
    for (lang, stopped, unrun, suite, policy) in [
        (
            hbs_ui::UiLanguage::Korean,
            "묶음 중단 · 실패 · fail_current.hbt · 3줄 · 기록 · 1 s · 가상",
            "시뮬레이션 실행 · 미평가(묶음 중단) · Power on draws nominal current",
            "실행 묶음 · nightly",
            "중단 정책 · 실패",
        ),
        (
            hbs_ui::UiLanguage::English,
            "Suite stopped · Failed · fail_current.hbt · line 3 · Record · 1 s · Virtual",
            "Simulation run · Not evaluated (Suite stopped) · Power on draws nominal current",
            "Run suite · nightly",
            "Stop policy · Failed",
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = rows(&mut v, &view);
        let (setup_at, setup_row) = ending(&rows, " · suite_setup");
        let (first, first_row) = find(&rows, "tests/fail_current.hbt");
        let (test, test_row) = ending(&rows, " · Power on draws high current");
        let (stop, stop_row) = find(&rows, stopped);
        let (second, second_row) = find(&rows, "tests/pass.hbt");
        let (unrun_at, unrun_row) = find(&rows, unrun);
        let (teardown_at, _) = ending(&rows, " · suite_teardown");
        assert!(
            setup_at < first
                && first < test
                && test < stop
                && stop < second
                && second < unrun_at
                && unrun_at < teardown_at,
            "{lang:?}: {rows:#?}"
        );
        assert_eq!(setup_row.1, 0, "{lang:?}");
        // The entries head their groups; their tests and the stop's row are below them.
        assert_eq!((first_row.1, first_row.2), (0, Icon::File), "{lang:?}");
        assert_eq!((second_row.1, second_row.2), (0, Icon::File), "{lang:?}");
        assert_eq!(test_row.1, 1, "{lang:?}: {test_row:?}");
        assert_eq!((stop_row.1, stop_row.2), (1, Icon::Warning), "{lang:?}");
        assert_eq!((unrun_row.1, unrun_row.2), (1, Icon::Info), "{lang:?}");
        let details = super::fx_ui2e::panel_rows(&mut v, &view, true);
        for fact in [suite, policy] {
            assert!(
                details.iter().any(|row| row == fact),
                "{lang:?} {fact}: {details:#?}"
            );
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance (묶음 준비 실패): a suite whose setup failed shows each of its tests
/// `오류(묶음 준비 실패)` (`Error`) under its entry, its setup's failed action, its teardown, and
/// the suite's `묶음 준비 실패` fact. Both languages. Catches the tests shown as a bare `오류`
/// (the reason dropped), as passed or unrun, and the failure laid on a file's setup.
#[gpui::test]
fn a_suite_whose_setup_failed_shows_each_test_so(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-suite-setup");
    let folder = record_folder(&root, "00000012", SETUP_FAILED);
    for (lang, failed, fact) in [
        (
            hbs_ui::UiLanguage::Korean,
            "시뮬레이션 실행 · 오류(묶음 준비 실패) · ",
            "nightly · 묶음 준비 실패",
        ),
        (
            hbs_ui::UiLanguage::English,
            "Simulation run · Error (Suite setup failed) · ",
            "nightly · Suite setup failed",
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = rows(&mut v, &view);
        let failed_rows: Vec<&(String, u16, Icon)> = rows
            .iter()
            .filter(|(label, ..)| label.starts_with(failed))
            .collect();
        assert_eq!(
            failed_rows
                .iter()
                .map(|(label, depth, icon)| (&label[failed.len()..], *depth, *icon))
                .collect::<Vec<_>>(),
            [
                ("Power on draws high current", 1, Icon::Error),
                ("Power on draws nominal current", 1, Icon::Error),
            ],
            "{lang:?}: {rows:#?}"
        );
        let (first, _) = find(&rows, "tests/fail_current.hbt");
        let (second, _) = find(&rows, "tests/pass.hbt");
        let (fact_at, fact_row) = find(&rows, fact);
        assert!(first < second && second < fact_at, "{lang:?}: {rows:#?}");
        assert_eq!(fact_row.2, Icon::Warning, "{lang:?}");
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
