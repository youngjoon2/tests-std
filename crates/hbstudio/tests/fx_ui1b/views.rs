//! Subviews and the source (FR-UXA-16, FR-UXA-17): what works on the text is shown in the
//! source, and the way back to it is always open.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_text::ByteRange;
use hbs_workspace::{NavRequest, NavTarget};

use super::{source, subview_of};
use crate::scenario::{caret, frame, open, run_title, start_scenario};
use crate::support::ScratchApp;

/// FR-UXA-16: catches editor commands and places of the text that go to a source the user does
/// not see. With `[단계]` in front, `편집기: 찾기` shows the source with its find bar; with
/// `[다이어그램]` in front, a navigation to a range (what a problem's or an outline row's Enter
/// asks) shows the source with the caret there. Before FX-UI1b both left the subview in front
/// and worked in the hidden source.
#[gpui::test]
fn editor_commands_and_places_show_the_source(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-subview-source");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    run_title(&mut h, "보기: 단계");
    h.settle();
    assert_ne!(subview_of(&h, id), Some(source()));
    run_title(&mut h, "편집기: 찾기");
    h.settle();
    assert_eq!(subview_of(&h, id), Some(source()));
    h.main_window().draw();
    assert_ne!(
        frame(&h, id).editor().find_status,
        hbs_ui::editor::FindStatus::Hidden,
        "no find bar in the source"
    );
    run_title(&mut h, "보기: 다이어그램");
    h.settle();
    assert_ne!(subview_of(&h, id), Some(source()));
    let path: Arc<std::path::Path> = Arc::from(scratch.project_path("tests/boot.hbt"));
    let navigator = h.read(|a, _| a.models().navigator().clone());
    navigator.update(&mut h.cx, |navigator, cx| {
        navigator.go_to(
            NavRequest {
                path,
                target: NavTarget::Range {
                    range: ByteRange { start: 5, end: 5 },
                    revision: None,
                },
            },
            cx,
        )
    });
    h.settle();
    assert_eq!(subview_of(&h, id), Some(source()));
    assert_eq!(caret(&h, id), 5);
}

/// FR-UXA-17: catches `보기: 원문` disabled in a read-only view. With the `.hbt` tab's `[CSV]`
/// in front the command runs and shows `[.hbt]`. Before FX-UI1b it was
/// `쓸 수 없음(이 탭에 해당 보기가 없음)`.
#[gpui::test]
fn view_source_leads_back_from_the_csv_view(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-view-source-csv");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    run_title(&mut h, "테스트 형식 전환");
    h.settle();
    assert_ne!(subview_of(&h, id), Some(source()));
    run_title(&mut h, "보기: 원문");
    h.settle();
    assert_eq!(subview_of(&h, id), Some(source()));
}

/// FR-UXA-57: catches a refused row of the converted view that leads nowhere. `bad.csv` is
/// shown as `.hbt`, whose first row is the refusal of the CSV's line 2; activating that row
/// shows the CSV source with the caret at line 2 (before FX-UI1b Enter did nothing).
#[gpui::test]
fn a_refused_row_of_the_converted_view_leads_to_its_line(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-refusal-line");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let input = include_str!("../../../../fixtures/s7/csv/refusal.csv");
    scratch.write(&scratch.project_path("bad.csv"), input.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, "bad.csv", NavTarget::Start);
    run_title(&mut h, "테스트 형식 전환");
    h.settle();
    assert_ne!(subview_of(&h, id), Some(source()));
    let tree = h.read(|a, cx| {
        let tab = a.tab_of(id).unwrap();
        let body = a
            .shell()
            .unwrap()
            .read(cx)
            .subview_body_for_test(&tab)
            .unwrap();
        match body.downcast::<hbs_view_source::TestFormatView>() {
            Ok(view) => view.read(cx).tree(),
            Err(_) => panic!("the converted view"),
        }
    });
    h.cx.update(|cx| {
        tree.update(cx, |_, cx| {
            cx.emit(hbs_ui::tree::TreeEvent::Activated { id: "1".into() })
        })
    });
    h.settle();
    assert_eq!(subview_of(&h, id), Some(source()));
    let second = input.find('\n').map(|at| at + 1);
    assert_eq!(Some(crate::scenario::caret(&h, id)), second);
}
