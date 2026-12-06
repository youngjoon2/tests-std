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

/// BB3-UI F7 and J96 8: without a document tab the view menu's `CSV` says `열린 문서 탭 없음`, as
/// its neighbour `원문` does; on a `.csv` tab, which has no source of that name, `원문` is off
/// with `이 탭에 해당 보기가 없음` and the CSV text is `보기: CSV`'s. Catches `CSV` saying
/// `이 탭에 해당 보기가 없음` without a tab, and `원문` picking the CSV text.
#[gpui::test]
fn the_view_items_say_why_without_a_tab_and_on_a_csv_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-view-items-csv");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let input = include_str!("../../../../fixtures/s7/csv/refusal.csv");
    scratch.write(&scratch.project_path("bad.csv"), input.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let item = |h: &crate::support::AppHarness, label: &str| {
        let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
        h.read(|_, cx| {
            menu.read(cx)
                .entries()
                .iter()
                .find(|entry| entry.label() == label)
                .map(|entry| {
                    (
                        entry.is_enabled(),
                        entry
                            .reason_in(hbs_ui::UiLanguage::Korean)
                            .map(ToString::to_string),
                    )
                })
                .unwrap_or_else(|| panic!("no menu item {label}"))
        })
    };
    let off = |why: &str| (false, Some(format!("쓸 수 없음({why})")));
    assert_eq!(item(&h, "CSV"), off("열린 문서 탭 없음"));
    assert_eq!(item(&h, "원문"), off("열린 문서 탭 없음"));
    let id = open(&mut h, &scratch, "bad.csv", NavTarget::Start);
    assert_eq!(item(&h, "원문"), off("이 탭에 해당 보기가 없음"));
    assert_eq!(item(&h, "CSV"), (true, None));
    run_title(&mut h, "테스트 형식 전환");
    h.settle();
    assert_ne!(subview_of(&h, id), Some(source()));
    run_title(&mut h, "보기: CSV");
    h.settle();
    assert_eq!(subview_of(&h, id), Some(source()));
}

/// J102 (BB3-FIX-REST): the view menu's source item has the name of the palette's command
/// `View: Source text` / `보기: 원문` after its group, `Source text` / `원문`, in both languages, and it picks
/// the source of the tab in front: the `.hbt` text of a test tab (from its steps), the TOML text
/// of a DUT profile's tab (from its form, FR-UXA-17); on a `.csv` tab it is off with
/// `이 탭에 해당 보기가 없음` (J96 8) and leaves the tab's view. Catches the name `원문 (.hbt)`,
/// which a TOML tab's source is not, and an item that does not do what the palette's command
/// does.
#[gpui::test]
fn the_view_menu_s_source_has_the_palette_s_name_and_picks_the_tab_s_source(
    cx: &mut TestAppContext,
) {
    use hbs_ui::UiLanguage::{English, Korean};
    use hbstudio::{COMMAND_VIEW_SOURCE, MENU, MenuTarget};

    let scratch = ScratchApp::new("fx-ui1b-view-menu-source");
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'
",
    );
    let input = include_str!("../../../../fixtures/s7/csv/refusal.csv");
    scratch.write(&scratch.project_path("bad.csv"), input.as_bytes());
    scratch.write(
        &scratch.project_path("duts/example.dut.toml"),
        b"schema=1
",
    );
    let mut h = start_scenario(cx, &scratch, None);
    // The item of the palette's command, and its group, in the menu's order of rows.
    let (group, index) = MENU
        .iter()
        .flat_map(|(group, items)| items.iter().map(move |(_, target)| (group, target)))
        .enumerate()
        .find(|(_, (_, target))| **target == MenuTarget::Command(COMMAND_VIEW_SOURCE))
        .map(|(index, (group, _))| (*group, index))
        .unwrap_or_else(|| panic!("no menu item of {COMMAND_VIEW_SOURCE}"));
    let title = hbstudio::COMMANDS_STAGE3
        .iter()
        .find(|(id, _)| *id == COMMAND_VIEW_SOURCE)
        .map(|(_, title)| *title)
        .unwrap_or_else(|| panic!("no command {COMMAND_VIEW_SOURCE}"));
    let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
    let entry =
        |h: &crate::support::AppHarness| h.read(|_, cx| menu.read(cx).entries()[index].clone());
    for (lang, name, command) in [
        (English, "Source text", "View: Source text"),
        (Korean, "원문", "보기: 원문"),
    ] {
        let label = entry(&h).label_in(lang).to_string();
        assert_eq!(label, name, "{lang:?}");
        assert_eq!(title.text(lang), command, "{lang:?}");
        assert_eq!(
            format!("{}: {label}", group.text(lang)),
            command,
            "{lang:?}"
        );
    }
    let choose = |h: &mut crate::support::AppHarness| {
        let shell = crate::scenario::shell(h);
        h.main_window().update(|window, cx| {
            shell.update(cx, |s, cx| s.choose_menu_entry(index, None, window, cx))
        });
        h.settle();
    };
    // A test tab: from its steps back to its `.hbt` text.
    let test = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    run_title(&mut h, "보기: 단계");
    h.settle();
    assert_ne!(subview_of(&h, test), Some(source()));
    assert!(entry(&h).is_enabled());
    choose(&mut h);
    assert_eq!(subview_of(&h, test), Some(source()));
    // A DUT profile's tab: from its form back to its TOML text.
    let profile = open(&mut h, &scratch, "duts/example.dut.toml", NavTarget::Start);
    assert_ne!(subview_of(&h, profile), Some(source()));
    assert!(entry(&h).is_enabled());
    choose(&mut h);
    assert_eq!(subview_of(&h, profile), Some(source()));
    // A `.csv` tab: off, and the tab's converted view stays in front.
    let csv = open(&mut h, &scratch, "bad.csv", NavTarget::Start);
    run_title(&mut h, "테스트 형식 전환");
    h.settle();
    let shown = subview_of(&h, csv);
    assert_ne!(shown, Some(source()));
    let off = entry(&h);
    assert!(!off.is_enabled());
    assert_eq!(
        off.reason_in(Korean).map(ToString::to_string),
        Some("쓸 수 없음(이 탭에 해당 보기가 없음)".to_owned())
    );
    assert_eq!(
        off.reason_in(English).map(ToString::to_string),
        Some("Unavailable (no such view for this tab)".to_owned())
    );
    choose(&mut h);
    assert_eq!(subview_of(&h, csv), shown);
    drop(h);
    scratch.finish();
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
fn all_three_long_csv_refusals_show_the_converter_detail_and_original_on_selection(
    cx: &mut TestAppContext,
) {
    use gpui::{Modifiers, TextRun, font, point, px, size};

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
    let (metrics, view) = h.read(|_, cx| {
        let shell = shell.read(cx);
        let view = shell
            .subview_body_for_test(&tab)
            .unwrap()
            .downcast::<hbs_view_source::TestFormatView>()
            .ok()
            .unwrap();
        (shell.frame().metrics.unwrap(), view)
    });
    let current_grid = || h.read(|_, cx| view.read(cx).csv_frame(cx).unwrap());
    let (frame, _) = current_grid();
    assert_eq!(metrics.rem_pixels(1.), 14.);
    assert_eq!(frame.columns.len(), 4);
    assert_eq!(frame.selected, Some(0));
    let original_width = frame.columns[3].size.width;
    assert!(
        frame.columns[..3]
            .iter()
            .all(|c| c.size.width < original_width)
    );
    let test = "the test title is not a decimal number above the one before (it is the TC# column)";
    let step =
        "the step title is not a decimal number above the one before (it is the Sequence column)";
    let indented_step = "  step Start the target";
    let reason_width = main.cx.debug_bounds("csv-cell-0-1").unwrap().size.width;
    main.cx.simulate_click(
        point(frame.columns[0].center().x, frame.rows[0].1.center().y),
        Modifiers::none(),
    );
    main.draw();
    for (line, detail, original) in [
        ("17", test, "test Boot banner and current"),
        ("21", step, indented_step),
        ("28", test, "test Marker in RAM"),
    ] {
        let (cells, viewport) = loop {
            let (frame, rows) = current_grid();
            let selected = frame.selected.unwrap();
            let pos = frame
                .rows
                .iter()
                .position(|(row, _)| *row == selected)
                .unwrap();
            if rows[pos][0].as_ref() == line {
                break (rows[pos].clone(), frame.viewport.unwrap());
            }
            main.key("down");
            assert_ne!(
                current_grid().0.selected,
                Some(selected),
                "missing refusal at line {line}"
            );
        };
        assert_eq!(cells[2].as_ref(), detail);
        assert_eq!(cells[3].as_ref(), original.trim_start());
        let reason = &cells[1];
        let width = main.update(|window, _| {
            window
                .text_system()
                .shape_line(
                    reason.clone(),
                    px(metrics.body_size()),
                    &[TextRun {
                        len: reason.len(),
                        font: font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        });
        assert!(
            width <= reason_width,
            "line {line}: {reason} needs {width:?}, available {reason_width:?}"
        );
        let detail_bounds =
            crate::lang::painted_at(&mut main, detail).expect("selected converter detail");
        let source_bounds = crate::lang::painted_at(&mut main, original)
            .expect("selected source, including indentation");
        assert!(detail_bounds.top() >= viewport.bottom());
        assert!(source_bounds.top() >= detail_bounds.bottom());
    }
    // Line 28 still owns the detail below the table. Only line 21's tooltip can
    // show its original indentation: the visible cell trims it.
    let (frame, rows) = current_grid();
    let row_at = |line: &str| {
        let pos = rows
            .iter()
            .position(|cells| cells[0].as_ref() == line)
            .unwrap();
        frame.rows[pos].0
    };
    let selected = row_at("28");
    assert_eq!(frame.selected, Some(selected));
    assert!(!crate::lang::painted(&mut main, indented_step));
    let cell = format!("csv-cell-{}-3", row_at("21"));
    crate::lang::hover(&mut main, Box::leak(cell.into_boxed_str()));
    let tooltip = main
        .cx
        .debug_bounds("tooltip")
        .expect("original cell tooltip");
    let text = crate::lang::painted_at(&mut main, indented_step)
        .expect("hovering line 21 preserves both leading spaces");
    assert!(tooltip.contains(&text.center()));
    assert_eq!(current_grid().0.selected, Some(selected));
}
