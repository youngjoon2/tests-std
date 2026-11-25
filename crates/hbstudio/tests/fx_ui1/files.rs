//! Files and what the screen says of them: a CSV tab reads its file again when it comes back
//! (FR-UXA-13), a TOML syntax error shows its place (FR-UXA-12), and the example is not made
//! under a bench connection that began while its folder was chosen (FR-UXA-38 (b)).

use gpui::TestAppContext;
use hbs_schema::Severity;
use hbs_station::BenchPhase;
use hbs_view_source::StripKind;
use hbs_view_welcome::WelcomeAction;
use hbs_workspace::NavTarget;

use super::connect_bench;
use crate::scenario::{frame, notices, open, shell, start_scenario};
use crate::start::launch;
use crate::support::{AppHarness, ScratchApp};

const CSV: &str = include_str!("../../../../fixtures/s7/csv/wait.csv");

fn text_of(h: &AppHarness, id: hbs_workspace::DocumentId) -> String {
    h.read(|a, cx| {
        a.models()
            .documents()
            .read(cx)
            .snapshot(id)
            .unwrap()
            .text
            .as_str()
            .to_owned()
    })
}

/// FR-UXA-13: catches a CSV tab that keeps the bytes it first read while the file changes. The
/// file is changed by another program while another tab is in front; Ctrl+PageUp brings the
/// CSV tab back and its document is the new bytes, as an import reads them. Opening it again
/// while it is in front reads it again too. Before FX-UI1 the tab kept the first bytes and no
/// way read the file again.
#[gpui::test]
fn a_csv_tab_reads_its_file_again_when_it_comes_back(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-csv-again");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let file = "tests/table.csv";
    scratch.write(&scratch.project_path(file), CSV.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let csv = open(&mut h, &scratch, file, NavTarget::Start);
    assert_eq!(text_of(&h, csv), CSV);
    open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    let changed = format!("{CSV}# changed elsewhere\n");
    scratch.write(&scratch.project_path(file), changed.as_bytes());
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-pageup");
    h.settle();
    assert_eq!(text_of(&h, csv), changed);
    let again = format!("{CSV}# changed again\n");
    scratch.write(&scratch.project_path(file), again.as_bytes());
    open(&mut h, &scratch, file, NavTarget::Start);
    assert_eq!(text_of(&h, csv), again);
    // Nothing of a read-only CSV is unsaved after reading it again.
    let dirty = h.read(|a, cx| a.models().documents().read(cx).snapshot(csv).unwrap().dirty);
    assert!(!dirty);
    drop(main);
    drop(h);
    scratch.finish();
}

/// FR-UXA-12: catches a TOML syntax error whose place shows nowhere. A bench file the parser
/// refuses on line 2 has one error in its diagnostic strip and a row `toml-syntax` at line 2 in
/// the problems panel. Before FX-UI1 the strip said only `레지스트리: 쓸 수 없음(TOML로 읽지
/// 못함)` and the panel had no row.
#[gpui::test]
fn a_toml_syntax_error_has_its_place_in_the_strip_and_the_problems(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-toml-place");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let file = "benches/desk.bench.toml";
    scratch.write(&scratch.project_path(file), b"name = \"a\"\nport = \n");
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let strip = frame(&h, id).strip().to_vec();
    let errors: Vec<_> = strip
        .iter()
        .filter(|item| item.kind == StripKind::Count(Severity::Error))
        .map(|item| item.text.to_string())
        .collect();
    assert_eq!(errors, ["문제 1"], "{strip:?}");
    let shell_view = shell(&h);
    h.main_window()
        .update(|window, cx| {
            shell_view.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_PROBLEMS, false, window, cx)
            })
        })
        .unwrap();
    h.settle();
    let problems = h.read(|a, _| a.problems_view()).unwrap();
    let rows: Vec<(String, u32)> = h.cx.read(|cx| {
        problems
            .read(cx)
            .frame(cx)
            .files
            .iter()
            .flat_map(|files| files.iter())
            .filter(|group| group.document == id)
            .flat_map(|group| group.rows.iter())
            .map(|row| (row.kind.to_string(), row.line))
            .collect()
    });
    assert_eq!(rows, [("toml-syntax".to_owned(), 2)]);
    drop(h);
    scratch.finish();
}

/// FR-UXA-38 (b): catches an example written under a bench connection that began while its
/// folder was chosen, then neither opened nor announced. The folder is chosen after the bench
/// connected: nothing is written and the notice says why.
#[gpui::test]
fn the_example_is_not_made_when_the_bench_connected_meanwhile(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-example-busy");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    h.main_window().draw();
    let welcome = h.read(|a, _| a.welcome_view()).expect("the welcome tab");
    welcome.update(&mut h.cx, |_, cx| cx.emit(WelcomeAction::OpenExample));
    h.settle();
    assert!(h.cx.did_prompt_for_paths());
    let _peer = connect_bench(&mut h, 1, BenchPhase::Disarmed);
    let parent = scratch.root().to_path_buf();
    h.cx.simulate_path_prompt_response(move |_| Some(vec![parent]));
    h.settle();
    assert!(!scratch.root().join("hbstudio-example").exists());
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(last, "쓸 수 없음(벤치 연결 또는 실행 중)");
    drop(h);
    scratch.finish();
}
