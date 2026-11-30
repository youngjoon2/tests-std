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

#[gpui::test]
fn all_three_long_csv_refusals_fit_in_the_default_english_studio(cx: &mut TestAppContext) {
    use gpui::{TextRun, font, px, size};

    let native = gpui_platform::current_platform(false).text_system();
    let fonts = TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, native);
    let scratch = ScratchApp::new("csv-refusal-width");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let mut h = start_scenario(&fonts, &scratch, None);
    let input = include_bytes!("../../../../fixtures/s2/example/tests/boot.hbt");
    scratch.write(&scratch.project_path("tests/refusals.hbt"), input);
    let doc = open(&mut h, &scratch, "tests/refusals.hbt", NavTarget::Start);
    let shell = crate::scenario::shell(&h);
    let tab = h.read(|a, _| a.tab_of(doc).unwrap());
    let mut main = h.main_window();
    main.cx.simulate_resize(size(px(1400.), px(860.)));
    main.update(|window, cx| {
        shell.update(cx, |s, cx| {
            s.set_subview(
                &tab,
                &hbs_shell::SubviewId::new("hbstudio.view.test-format").unwrap(),
                window,
                cx,
            )
        })
    })
    .unwrap();
    h.settle();
    main.draw();
    let (metrics, frame, rows) = h.read(|_, cx| {
        let shell = shell.read(cx);
        let view = shell
            .subview_body_for_test(&tab)
            .unwrap()
            .downcast::<hbs_view_source::TestFormatView>()
            .ok()
            .unwrap();
        let (frame, rows) = view.read(cx).csv_frame(cx).unwrap();
        (shell.frame().metrics.unwrap(), frame, rows)
    });
    assert_eq!(metrics.rem_pixels(1.), 14.);
    assert_eq!(frame.columns.len(), 4);
    assert_eq!(frame.selected, Some(0));
    let test = "the test title is not a decimal number above the one before (it is the TC# column)";
    let step =
        "the step title is not a decimal number above the one before (it is the Sequence column)";
    // All refusal rows use the same four grid columns. These inner cells exclude the
    // table padding and dividers, so a shaped line that fits here is fully visible.
    let reason_width = main.cx.debug_bounds("csv-cell-0-1").unwrap().size.width;
    let detail_width = main.cx.debug_bounds("csv-cell-0-2").unwrap().size.width;
    for (line, detail) in [("17", test), ("21", step), ("28", test)] {
        let cells = rows
            .iter()
            .find(|cells| cells[0].as_ref() == line)
            .expect("refusal row in the ordinary Studio viewport");
        assert_eq!(cells[2].as_ref(), detail);
        for (column, available) in [(1, reason_width), (2, detail_width)] {
            let words = &cells[column];
            let width = main.update(|window, _| {
                window
                    .text_system()
                    .shape_line(
                        words.clone(),
                        px(metrics.body_size()),
                        &[TextRun {
                            len: words.len(),
                            font: font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(
                width <= available,
                "line {line}: {words} needs {width:?}, available {available:?}"
            );
        }
    }
}
