//! FX-UI3 (FR judgment 96 on the FX-GEN-W2 request 1, which is FX-BRK's request 2, and on the
//! FX-PRJ request 1; `ux.md` 2.1.2): a command that cannot run is listed off in the palette with
//! its reason. The breakpoint list's three actions ask the list (`BreakpointList::reason`), the
//! project check asks the check (`ProjectCheck::refusal`); before FX-UI3 the rows looked on and
//! a notice said why only once they were run.

use gpui::TestAppContext;
use hbs_view_run::{BreakpointAction, BreakpointList};
use hbs_workspace::NavTarget;
use hbstudio::fixtures::part4 as hand;

use crate::scenario::{self as editor, palette_query};
use crate::support::{AppHarness, ScratchApp};

/// The reason of the palette's row `title` as the palette shows it; `None` for a row that is
/// on.
pub(crate) fn reason(h: &mut AppHarness, title: &str) -> Option<String> {
    let picker = palette_query(h, title);
    let found = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .find(|item| item.label.as_ref() == title)
            .map(|item| item.disabled_reason.as_ref().map(|r| r.to_string()))
    });
    h.main_window().key("escape");
    h.settle();
    match found {
        Some(reason) => reason,
        None => panic!("no palette row {title}"),
    }
}

/// The three actions of the list with their palette titles.
const ACTIONS: [(BreakpointAction, &str); 3] = [
    (BreakpointAction::GoTo, "중단점: 고른 중단점의 줄로 가기"),
    (BreakpointAction::Remove, "중단점: 고른 중단점 지우기"),
    (BreakpointAction::RemoveAll, "중단점: 모두 지우기"),
];

fn list(h: &AppHarness) -> gpui::Entity<BreakpointList> {
    h.read(|a, cx| {
        a.run_panel()
            .unwrap_or_else(|| panic!("no run panel"))
            .read(cx)
            .breakpoints()
    })
}

/// What the list itself says of each action now, as the palette writes a reason.
fn the_lists(h: &AppHarness) -> Vec<Option<String>> {
    let list = list(h);
    h.cx.read(|cx| {
        ACTIONS
            .iter()
            .map(|(action, _)| {
                list.read(cx)
                    .reason(*action, cx)
                    .map(|why| format!("쓸 수 없음({})", why.korean))
            })
            .collect()
    })
}

fn the_palettes(h: &mut AppHarness) -> Vec<Option<String>> {
    ACTIONS.iter().map(|(_, title)| reason(h, title)).collect()
}

/// Acceptance 4: with no breakpoint the list's three actions are off with `중단점 없음`; with a
/// breakpoint and none chosen, the go-to and the remove are off with `고른 중단점 없음` and the
/// remove-all is on; with the row chosen, all are on. In every state the palette's reason is the
/// list's own. `중단점: 목록 보기` is on while there is a run panel. Catches the rows of before
/// FX-UI3 (always on, a notice after running), and a palette reason that is not the list's.
#[gpui::test]
fn the_breakpoint_commands_are_off_with_the_lists_reason(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui3-palette-breakpoints");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let none = Some("쓸 수 없음(중단점 없음)".to_owned());
    assert_eq!(the_palettes(&mut h), [none.clone(), none.clone(), none]);
    assert_eq!(the_palettes(&mut h), the_lists(&h));
    assert_eq!(reason(&mut h, "중단점: 목록 보기"), None);
    // One breakpoint, set with F9 on line 9 of the example's test file.
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, 9));
    editor::press(&mut h, "f9");
    h.settle();
    let breakpoints = list(&h);
    assert_eq!(h.cx.read(|cx| breakpoints.read(cx).rows().len()), 1);
    let lists = the_lists(&h);
    assert_eq!(lists[2], None, "remove-all is on with a breakpoint");
    assert_eq!(the_palettes(&mut h), lists);
    // The row chosen in the list.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "home");
    h.settle();
    assert_eq!(the_lists(&h), [None, None, None]);
    assert_eq!(the_palettes(&mut h), [None, None, None]);
    drop(h);
    scratch.finish();
}

/// FX-PRJ request 1: `문제: 프로젝트 검사` is off with `열린 폴더 없음` before a folder is open,
/// and on once the folder is scanned; without a pack location there is no problems panel and
/// the row is off with `팩 자리를 받지 않음`. Catches the row of before FX-UI3 (always on, the
/// refusal a notice after running).
#[gpui::test]
fn the_project_check_is_off_with_its_reason_until_a_check_would_start(
    cx: &mut TestAppContext,
    without_packs: &mut TestAppContext,
) {
    const TITLE: &str = "문제: 프로젝트 검사";
    let scratch = ScratchApp::new("fx-ui3-palette-project");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    assert_eq!(
        reason(&mut h, TITLE).as_deref(),
        Some("쓸 수 없음(열린 폴더 없음)")
    );
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    assert_eq!(reason(&mut h, TITLE), None);
    drop(h);
    let mut h = AppHarness::start(without_packs, scratch.inputs()).unwrap();
    h.settle();
    assert_eq!(
        reason(&mut h, TITLE).as_deref(),
        Some("쓸 수 없음(팩 자리를 받지 않음)")
    );
    drop(h);
    scratch.finish();
}
