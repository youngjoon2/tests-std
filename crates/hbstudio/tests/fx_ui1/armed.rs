//! FR-UXA-2: while the bench is armed the safety fields are read-only and the safety rule wins
//! (design 10 "DUT 프로필 쪽", S4-G5). The settings views check it themselves; the source view,
//! the save key and every other caller of the documents service are refused there too.

use gpui::TestAppContext;
use hbs_station::BenchPhase;
use hbs_text::{ByteRange, Patch};
use hbs_workspace::{EditFailure, EditMerge, NavTarget, SaveError};

use super::{bench_phase, connect_bench};
use crate::scenario::{focus_view, notices, open, run_title, start_scenario};
use crate::support::{AppHarness, ScratchApp};

const PROFILE: &str = "duts/board.dut.toml";
const PROFILE_TEXT: &str = "schema = 1\nname = 'board'\n";
const BENCH: &str = "benches/desk.bench.toml";
const BENCH_TEXT: &str = "name = 'desk'\n";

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

/// Catches a DUT profile or bench file that a view other than the settings views edits or
/// saves while the bench is armed. Unarmed, `x` typed in the profile's source view is an
/// edit. Armed: `y` changes nothing and the notice names the read-only safety fields; Ctrl+S
/// writes nothing and says why; the service refuses an edit, an undo and a save of the bench
/// file too. Disarmed again: the save writes the edit made before. Before FX-UI1 the armed
/// edit and the save both went through.
#[gpui::test]
fn safety_files_are_read_only_in_every_view_while_armed(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-armed-files");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(PROFILE), PROFILE_TEXT.as_bytes());
    scratch.write(&scratch.project_path(BENCH), BENCH_TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let profile = open(&mut h, &scratch, PROFILE, NavTarget::Start);
    run_title(&mut h, "보기: 원문");
    h.settle();
    focus_view(&mut h, profile);
    let mut main = h.main_window();
    main.keys("x");
    h.settle();
    assert_eq!(text_of(&h, profile), format!("x{PROFILE_TEXT}"));
    let _peer = connect_bench(&mut h, 1, BenchPhase::Armed);
    assert!(h.read(|a, cx| a.models().documents().read(cx).safety_locked()));
    focus_view(&mut h, profile);
    let mut main = h.main_window();
    main.keys("y");
    h.settle();
    assert_eq!(text_of(&h, profile), format!("x{PROFILE_TEXT}"));
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(last, "편집: 쓸 수 없음(안전 항목 읽기 전용)");
    main.key("ctrl-s");
    h.settle();
    assert_eq!(
        scratch.read(&scratch.project_path(PROFILE)).unwrap(),
        PROFILE_TEXT.as_bytes()
    );
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(last, "저장하지 못함: 안전 항목 읽기 전용");
    // The service itself, for the bench file: any caller is refused.
    let bench = open(&mut h, &scratch, BENCH, NavTarget::Start);
    let documents = h.read(|a, _| a.models().documents().clone());
    let revision = documents.read_with(&h.cx, |d, _| d.snapshot(bench).unwrap().revision);
    let edited = documents.update(&mut h.cx, |d, cx| {
        d.edit(
            bench,
            revision,
            &[Patch {
                range: ByteRange { start: 0, end: 0 },
                text: "# x\n".into(),
            }],
            EditMerge::NewStep,
            cx,
        )
    });
    assert_eq!(edited.err(), Some(EditFailure::SafetyLocked));
    let undone = documents.update(&mut h.cx, |d, cx| d.undo(profile, cx));
    assert_eq!(undone.err(), Some(EditFailure::SafetyLocked));
    let saved = documents.update(&mut h.cx, |d, cx| d.save(bench, cx));
    assert_eq!(saved.err(), Some(SaveError::SafetyLocked));
    assert_eq!(text_of(&h, bench), BENCH_TEXT);
    // Known safe again: the edit made before is saved.
    bench_phase(&mut h, 2, BenchPhase::Disarmed);
    assert!(!h.read(|a, cx| a.models().documents().read(cx).safety_locked()));
    let saved = documents.update(&mut h.cx, |d, cx| d.save(profile, cx));
    assert!(saved.is_ok(), "{saved:?}");
    h.settle();
    assert_eq!(
        scratch.read(&scratch.project_path(PROFILE)).unwrap(),
        format!("x{PROFILE_TEXT}").as_bytes()
    );
    drop(main);
    drop(h);
    scratch.finish();
}
