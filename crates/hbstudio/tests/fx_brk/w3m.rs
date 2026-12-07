//! Package UXR-W3M through the assembly (contract change UXR-C4, ADR 0072 decision 2; `ux.md` 7.2
//! 「중단점의 유지와 켜고 끄기」, ACC-7.47): breakpoints that outlive their document's tab and the
//! app, strict reattachment, turning a breakpoint off and on from the list and the source's
//! context menu, and F9 on a line whose breakpoint is off. No engine runs here (`debug.rs` has
//! the runs): without a DUT profile the rows are `중단점 확인 대기`, and only the place and the word
//! `중단점 꺼 둠` or `중단점 위치 잃음` are looked at.
use super::*;
use hbs_workspace::{Breakpoint, DocumentId, ui_state_from_text};

const KEEP: &str = "tests/keep.hbt";
const OTHER: &str = "tests/other.hbt";
const TEXT: &str = "test Keep\n  wait 1 ms\n  wait 2 ms\n  wait 3 ms\n";

fn entries(h: &AppHarness, doc: DocumentId) -> Vec<Breakpoint> {
    h.read(|a, cx| {
        a.models()
            .documents()
            .read(cx)
            .breakpoints(doc)
            .map(|set| set.entries().to_vec())
            .unwrap_or_default()
    })
}

/// The open document of the project file `relative`, if it is open.
fn open_now(h: &AppHarness, scratch: &ScratchApp, relative: &str) -> Option<DocumentId> {
    crate::start::document_at(h, &scratch.project_path(relative))
}

/// Closes the tab of `doc` with Ctrl+W in its editor.
fn close(h: &mut AppHarness, doc: DocumentId) {
    editor::focus_view(h, doc);
    editor::press(h, "ctrl-w");
    h.settle();
}

/// `(place, state)` of every row.
fn shown(h: &AppHarness) -> Vec<(String, Option<String>)> {
    rows(h)
        .iter()
        .map(|r| {
            (
                r.place.to_string(),
                r.state.as_ref().map(|(t, _)| t.to_string()),
            )
        })
        .collect()
}

/// The words of the source's context menu at the start of the 1-based `line` of `doc`.
fn context_menu(h: &mut AppHarness, doc: DocumentId, line: usize) -> Vec<String> {
    let text = editor::text(h, doc);
    editor::focus_view(h, doc);
    editor::caret_at(h, doc, editor::line_start(&text, line));
    editor::press(h, "shift-f10");
    h.settle();
    h.main_window().draw();
    editor::menu_labels(h, doc)
}

/// Moves the open context menu of `doc` to its item `at` with `down` (the keys pass over what
/// cannot be chosen) and accepts it with `enter`.
fn choose(h: &mut AppHarness, doc: DocumentId, at: usize) {
    for _ in 0..8 {
        h.main_window().draw();
        let active = editor::frame(h, doc)
            .editor()
            .menu
            .as_ref()
            .and_then(|menu| menu.active);
        if active == Some(at) {
            editor::press(h, "enter");
            h.settle();
            return;
        }
        editor::press(h, "down");
    }
    panic!("the menu never reached item {at}");
}

/// The point in the gutter of the 1-based `line` of `doc` as last drawn.
fn gutter_spot(h: &mut AppHarness, doc: DocumentId, line: usize) -> gpui::Point<gpui::Pixels> {
    h.main_window().draw();
    let frame = editor::frame(h, doc);
    let gutter = frame.editor().gutter.expect("a gutter");
    let row = frame
        .editor()
        .rows
        .iter()
        .find(|row| row.row + 1 == line)
        .expect("a painted row");
    // Past the run markers' column, where the line number stands.
    gpui::point(gutter.right() - gpui::px(20.), row.bounds.center().y)
}

/// The words of the menu the right button opens in the gutter of the 1-based `line` of `doc`.
fn gutter_menu(h: &mut AppHarness, doc: DocumentId, line: usize) -> Vec<String> {
    let at = gutter_spot(h, doc, line);
    let mut main = h.main_window();
    main.cx
        .simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::none());
    main.cx
        .simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::none());
    main.draw();
    h.settle();
    editor::menu_labels(h, doc)
}

/// Package UXR-T1, acceptance 4 (`ux.md` 7.2): the right button on a breakpoint's mark in the
/// gutter opens the menu of that breakpoint, in each language, which turns it off and on with the
/// keyboard, whatever line the caret is on and whatever had the focus; the mark changes shape with
/// it, and the word of the one turned off is the mark's tooltip. On a line without a breakpoint
/// there is no such item. Catches the menu of the caret's line, an item that turns another line's
/// breakpoint, a menu the keys do not reach, the same mark on and off, and a mark without its
/// word.
#[gpui::test]
fn the_gutter_marks_menu_turns_its_lines_breakpoint_off_and_on(cx: &mut TestAppContext) {
    for (code, off, on, word) in [
        ("ko", "중단점 끄기", "중단점 켜기", "중단점 꺼 둠"),
        (
            "en",
            "Disable breakpoint",
            "Enable breakpoint",
            "Breakpoint off",
        ),
    ] {
        let scratch = ScratchApp::new(&format!("uxr-t1-gutter-{code}"));
        let language = format!("language = '{code}'\n");
        scratch.write(&scratch.settings_file(), language.as_bytes());
        let inputs = crate::support::engine::install(&scratch);
        scratch.write(&scratch.project_path(KEEP), TEXT.as_bytes());
        let mut h = launch(cx, &scratch, inputs);
        f9(&mut h, &scratch, KEEP, 2);
        f9(&mut h, &scratch, KEEP, 3);
        let keep = open_now(&h, &scratch, KEEP).expect("keep.hbt is open");
        let text = editor::text(&h, keep);
        let [two, three] = [2, 3].map(|n| editor::line_id(&text, n));
        // The caret is on line 3; the menu is line 2's.
        assert_eq!(gutter_menu(&mut h, keep, 2), [off]);
        editor::press(&mut h, "enter");
        h.settle();
        assert_eq!(
            entries(&h, keep),
            [Breakpoint::Off(two), Breakpoint::Set(three)]
        );
        assert_eq!(gutter(&mut h, &scratch, KEEP, 1), Some(GutterMark::Off));
        assert_ne!(gutter(&mut h, &scratch, KEEP, 2), Some(GutterMark::Off));
        let at = gutter_spot(&mut h, keep, 2);
        // The mark's tooltip after its delay. No panel is open to show the word elsewhere.
        let selector: &'static str = Box::leak(hbs_ui::text_selector(word).into_boxed_str());
        let mut main = h.main_window();
        assert!(main.cx.debug_bounds(selector).is_none());
        for dx in [0., 1.] {
            let at = at + gpui::point(gpui::px(dx), gpui::px(0.));
            main.cx
                .simulate_mouse_move(at, None::<gpui::MouseButton>, gpui::Modifiers::none());
            main.draw();
        }
        main.cx
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        main.draw();
        assert!(main.cx.debug_bounds(selector).is_some(), "{word}");
        drop(main);
        assert_eq!(gutter_menu(&mut h, keep, 2), [on]);
        editor::press(&mut h, "enter");
        h.settle();
        assert_eq!(
            entries(&h, keep),
            [Breakpoint::Set(two), Breakpoint::Set(three)]
        );
        // A line without a breakpoint: the text's menu, without the item.
        let menu = gutter_menu(&mut h, keep, 4);
        assert!(
            !menu.is_empty() && !menu.iter().any(|item| item == off || item == on),
            "{menu:?}"
        );
        drop(h);
        scratch.finish();
    }
}

/// ACC-7.47, first two sentences, with the list's `space` and F9 (`ux.md` 7.1, 7.2): two
/// breakpoints of a file, one turned off with `space` in the list, stay when the file's tab
/// closes (the list shows them from the project's kept breakpoints) and come back on their lines,
/// on and off as they were, when it opens again; F9 on the line of the one turned off takes it
/// away; the source's context menu turns a breakpoint off and on. The breakpoints of a file closed
/// and of a file open at the quit are in the UI state and on their lines in the restarted app.
/// Catches a close or a quit that drops breakpoints, a reopen or restart that does not put them
/// back or turns an `Off` on, an F9 that turns an `Off` on, and a list or menu that does not turn
/// the breakpoint it names.
#[gpui::test]
fn breakpoints_stay_through_a_closed_tab_and_a_restart(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-w3m-keep");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(KEEP), TEXT.as_bytes());
    scratch.write(&scratch.project_path(OTHER), TEXT.as_bytes());
    let mut h = launch(cx_a, &scratch, inputs);
    f9(&mut h, &scratch, KEEP, 2);
    f9(&mut h, &scratch, KEEP, 4);
    // `space` in the list turns line 4 off; the row says so.
    editor::run_title(&mut h, "중단점: 목록 보기");
    h.settle();
    editor::press(&mut h, "end");
    editor::press(&mut h, "space");
    h.settle();
    h.main_window().draw();
    let keep = open_now(&h, &scratch, KEEP).unwrap_or_else(|| panic!("keep.hbt is not open"));
    let text = editor::text(&h, keep);
    let (two, four) = (editor::line_id(&text, 2), editor::line_id(&text, 4));
    assert_eq!(
        entries(&h, keep),
        [Breakpoint::Set(two), Breakpoint::Off(four)]
    );
    let off = Some("중단점 꺼 둠".to_owned());
    assert_eq!(shown(&h)[1], ("tests/keep.hbt · 4줄".into(), off.clone()));
    assert_eq!(gutter(&mut h, &scratch, KEEP, 3), Some(GutterMark::Off));
    // The tab closes: the list keeps both rows, the one turned off still off.
    close(&mut h, keep);
    assert_eq!(open_now(&h, &scratch, KEEP), None);
    h.main_window().draw();
    assert_eq!(
        shown(&h),
        [
            ("tests/keep.hbt · 2줄".into(), None),
            ("tests/keep.hbt · 4줄".into(), off.clone()),
        ]
    );
    // Opened again: on their lines, on and off as they were.
    let keep = editor::open(&mut h, &scratch, KEEP, NavTarget::Start);
    let text = editor::text(&h, keep);
    let (two, four) = (editor::line_id(&text, 2), editor::line_id(&text, 4));
    assert_eq!(
        entries(&h, keep),
        [Breakpoint::Set(two), Breakpoint::Off(four)]
    );
    // F9 on the line whose breakpoint is off takes it away.
    f9(&mut h, &scratch, KEEP, 4);
    assert_eq!(entries(&h, keep), [Breakpoint::Set(two)]);
    // The context menu of line 2 turns its breakpoint off, then on.
    let menu = context_menu(&mut h, keep, 2);
    let at = menu
        .iter()
        .position(|label| label == "중단점 끄기")
        .unwrap_or_else(|| panic!("no item to turn it off: {menu:?}"));
    choose(&mut h, keep, at);
    h.settle();
    assert_eq!(entries(&h, keep), [Breakpoint::Off(two)]);
    let menu = context_menu(&mut h, keep, 2);
    assert!(menu.iter().any(|label| label == "중단점 켜기"), "{menu:?}");
    editor::press(&mut h, "escape");
    h.settle();
    // No item on a line without a breakpoint.
    let menu = context_menu(&mut h, keep, 3);
    assert!(
        !menu.iter().any(|label| label.starts_with("중단점")),
        "{menu:?}"
    );
    editor::press(&mut h, "escape");
    h.settle();
    // Another file's breakpoint, its tab closed before the quit.
    f9(&mut h, &scratch, OTHER, 3);
    let other = open_now(&h, &scratch, OTHER).unwrap_or_else(|| panic!("other.hbt is not open"));
    close(&mut h, other);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    drop(main);
    h.settle();
    drop(h);
    let saved = ui_state_from_text(&scratch.read(&scratch.ui_state_file()).unwrap_or_default())
        .unwrap_or_else(|fault| panic!("{fault:?}"));
    assert_eq!(saved.breakpoints.len(), 1, "{:?}", saved.breakpoints);
    assert_eq!(
        saved.breakpoints[0]
            .files
            .iter()
            .map(|f| (f.path.to_path_buf(), f.breakpoints.len()))
            .collect::<Vec<_>>(),
        [
            (Path::new("tests").join("keep.hbt"), 1),
            (Path::new("tests").join("other.hbt"), 1),
        ]
    );
    // The restarted app: keep.hbt opens with its session, line 2 off; other.hbt is listed.
    let mut b = AppHarness::start(cx_b, crate::support::engine::install(&scratch))
        .unwrap_or_else(|error| panic!("restarting: {error:?}"));
    b.settle();
    let keep = open_now(&b, &scratch, KEEP).unwrap_or_else(|| panic!("the session lost keep.hbt"));
    let text = editor::text(&b, keep);
    assert_eq!(
        entries(&b, keep),
        [Breakpoint::Off(editor::line_id(&text, 2))]
    );
    b.main_window().draw();
    b.settle();
    assert_eq!(
        shown(&b),
        [
            ("tests/keep.hbt · 2줄".into(), off),
            ("tests/other.hbt · 3줄".into(), None),
        ]
    );
    drop(b);
    scratch.finish();
}

/// ACC-7.47, the strict rule and acceptance 2 of the brief: a file changed while its tab was
/// closed, its breakpoint's line 3 now another text and that text on line 4. Opened again, no
/// line holds a breakpoint (the gutter has no mark on line 4), and the list keeps the breakpoint
/// with its kept line and text and `중단점 위치 잃음`; `space` on it is refused with that word.
/// Catches a reattachment to the line with the same text, and one that drops the breakpoint.
#[gpui::test]
fn a_breakpoint_whose_line_changed_while_closed_is_lost_and_not_moved(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-w3m-lost");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(KEEP), TEXT.as_bytes());
    let mut h = launch(cx, &scratch, inputs);
    f9(&mut h, &scratch, KEEP, 3);
    let keep = open_now(&h, &scratch, KEEP).unwrap_or_else(|| panic!("keep.hbt is not open"));
    close(&mut h, keep);
    scratch.write(
        &scratch.project_path(KEEP),
        b"test Keep\n  wait 1 ms\n  wait 9 ms\n  wait 2 ms\n",
    );
    let keep = editor::open(&mut h, &scratch, KEEP, NavTarget::Start);
    assert_eq!(entries(&h, keep), []);
    assert_eq!(gutter(&mut h, &scratch, KEEP, 3), None);
    assert_eq!(gutter(&mut h, &scratch, KEEP, 2), None);
    h.main_window().draw();
    h.settle();
    let rows = rows(&h);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].place.as_ref(), rows[0].text.as_ref()),
        ("tests/keep.hbt · 3줄", "wait 2 ms")
    );
    assert_eq!(
        rows[0].state.as_ref().map(|(t, _)| t.as_ref()),
        Some("중단점 위치 잃음")
    );
    let list = list(&h);
    let refused = h.cx.update(|cx| {
        list.update(cx, |l, cx| {
            let first = l.list();
            first.update(cx, |v, cx| v.select(0, cx)).ok();
            l.perform(hbs_view_run::BreakpointAction::Toggle, cx)
        })
    });
    assert_eq!(
        refused.map_err(|e| e.text(hbs_ui::UiLanguage::Korean)),
        Err("쓸 수 없음(중단점 위치 잃음)".to_owned())
    );
    drop(h);
    scratch.finish();
}
