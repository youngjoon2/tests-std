//! FR-UXA-53: one context menu from the right button, `shift-f10` and the menu key, with the
//! clipboard items and the line's structure edit (`hbs_ui.md` 28.18, `hbs_view_source.md`
//! 9.11).

use gpui::{Focusable, Modifiers, MouseButton, TestAppContext};
use hbs_ui::editor::MenuPurpose;
use hbs_workspace::{DocumentId, NavTarget};

use super::{language, select};
use crate::scenario::{
    caret, caret_at, focus_view, frame, line_end, line_id, line_of, line_start, menu, open, press,
    start_scenario, text, view,
};
use crate::support::{AppHarness, ScratchApp};

const TEST: &str = "uses supply main\ntest Boot\n  main.on\n  wait 1 s  # settle\n";

/// The labels and the notes of the menu the source of `id` shows.
fn shown(h: &AppHarness, id: DocumentId) -> Vec<(String, Option<String>)> {
    let menu = menu(h, id).expect("a menu");
    assert_eq!(menu.purpose, MenuPurpose::Context);
    menu.items
        .iter()
        .map(|item| {
            (
                item.label.to_string(),
                item.note.as_ref().map(ToString::to_string),
            )
        })
        .collect()
}

/// Presses the right button on the 1-based line `number` of the source of `id`.
fn right_click(h: &mut AppHarness, id: DocumentId, number: usize) {
    h.main_window().draw();
    let row = frame(h, id)
        .editor()
        .rows
        .iter()
        .find(|row| row.number == number)
        .map(|row| row.bounds)
        .expect("a painted row");
    let at = gpui::point(row.left() + (row.size.width / 2.), row.center().y);
    let mut main = h.main_window();
    main.cx
        .simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    main.cx
        .simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    main.draw();
    h.settle();
}

/// Catches a right button that opens the structure editor with no clipboard items, items that
/// cannot be chosen hidden or without a reason, and a menu that is not in the window's language
/// (FR-UXA-53). The press moves the caret to the line, the menu has the five items in order,
/// cut and copy say `선택 없음` and paste `클립보드에 글 없음`, and its structure item opens the
/// structure editor at the pressed line. Before FX-AUTH the press opened the editor at once.
#[gpui::test]
fn the_right_button_opens_the_context_menu_in_each_language(cx: &mut TestAppContext) {
    for (code, labels, no_selection, no_clipboard) in [
        (
            "ko",
            ["잘라내기", "복사", "붙여넣기", "모두 선택", "구조 편집"],
            "쓸 수 없음(선택 없음)",
            "쓸 수 없음(클립보드에 글 없음)",
        ),
        (
            "en",
            ["Cut", "Copy", "Paste", "Select all", "Edit structure"],
            "Unavailable (no selection)",
            "Unavailable (no text on the clipboard)",
        ),
    ] {
        let scratch = ScratchApp::new(&format!("fx-auth-menu-{code}"));
        language(&scratch, code);
        let mut h = start_scenario(cx, &scratch, None);
        let file = "tests/boot.hbt";
        scratch.write(&scratch.project_path(file), TEST.as_bytes());
        let id = open(&mut h, &scratch, file, NavTarget::Start);
        h.cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
        right_click(&mut h, id, 3);
        assert_eq!(line_of(&text(&h, id), caret(&h, id)), 3, "{code}");
        let items = shown(&h, id);
        let expected: Vec<(String, Option<String>)> = labels
            .iter()
            .zip([
                Some(no_selection),
                Some(no_selection),
                Some(no_clipboard),
                None,
                None,
            ])
            .map(|(label, note)| ((*label).to_owned(), note.map(str::to_owned)))
            .collect();
        assert_eq!(items, expected, "{code}");
        let drawn = frame(&h, id).editor().menu.clone().expect("drawn");
        assert_eq!(drawn.purpose, MenuPurpose::Context);
        assert_eq!(
            drawn.active,
            Some(3),
            "{code}: the first item that can be chosen"
        );
        assert!(
            drawn
                .rows
                .iter()
                .all(|row| row.available == (row.index >= 3))
        );
        // The keys pass over what cannot be chosen: down reaches the structure item, down
        // again comes back to select all.
        press(&mut h, "down");
        press(&mut h, "down");
        h.main_window().draw();
        assert_eq!(
            frame(&h, id).editor().menu.as_ref().unwrap().active,
            Some(3)
        );
        press(&mut h, "down");
        press(&mut h, "enter");
        h.settle();
        assert!(menu(&h, id).is_none());
        let dialog = h
            .read(|a, _| a.author_dialog())
            .expect("the structure editor");
        let line = h.cx.read(|cx| dialog.read(cx).line());
        assert_eq!(line, Some(line_id(&text(&h, id), 3)), "{code}");
        press(&mut h, "escape");
        h.settle();
        drop(h);
        scratch.finish();
    }
}

/// Catches keys that do not open the menu, a menu opened elsewhere than the caret, an
/// `escape` that leaves it open or takes the focus away, and clipboard items that do not do
/// what their keys do: `shift-f10` and the menu key open it at the caret, `escape` closes it
/// with the focus still in the source, copy puts the selection on the clipboard and cut takes
/// it out of the text as one undo step.
#[gpui::test]
fn the_keys_open_the_menu_at_the_caret_and_its_items_act(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-auth-menu-keys");
    language(&scratch, "ko");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/boot.hbt";
    scratch.write(&scratch.project_path(file), TEST.as_bytes());
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let at = line_start(&text(&h, id), 4) + 2;
    caret_at(&mut h, id, at);
    focus_view(&mut h, id);
    let focus = h.cx.read(|cx| view(&h, id).read(cx).focus_handle(cx));
    for key in ["shift-f10", "menu"] {
        press(&mut h, key);
        h.main_window().draw();
        let shown = menu(&h, id).unwrap_or_else(|| panic!("{key} opened no menu"));
        assert_eq!(shown.anchor, at, "{key}");
        assert_eq!(shown.purpose, MenuPurpose::Context);
        press(&mut h, "escape");
        h.main_window().draw();
        assert!(menu(&h, id).is_none(), "{key}");
        assert!(h.main_window().is_focused(&focus), "{key}");
    }
    let start = line_start(&text(&h, id), 3) + 2;
    let end = line_end(&text(&h, id), 3);
    select(&mut h, id, start..end);
    focus_view(&mut h, id);
    press(&mut h, "shift-f10");
    h.main_window().draw();
    assert_eq!(
        menu(&h, id).unwrap().items[..2]
            .iter()
            .map(|item| item.note.is_none())
            .collect::<Vec<_>>(),
        [true, true]
    );
    // Copy: the second item.
    press(&mut h, "down");
    press(&mut h, "enter");
    h.settle();
    let copied = h.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("main.on"));
    assert_eq!(text(&h, id).as_str(), TEST);
    // Cut: the first item, one undo step.
    press(&mut h, "shift-f10");
    h.main_window().draw();
    press(&mut h, "enter");
    h.settle();
    assert_eq!(
        text(&h, id).as_str(),
        "uses supply main\ntest Boot\n  \n  wait 1 s  # settle\n"
    );
    press(&mut h, "ctrl-z");
    h.settle();
    assert_eq!(text(&h, id).as_str(), TEST);
    drop(h);
    scratch.finish();
}

/// Presses the left button once on the row `index` of the menu the source of `id` drew.
fn click_row(h: &mut AppHarness, id: DocumentId, index: usize) {
    h.main_window().draw();
    let drawn = frame(h, id).editor().menu.clone().expect("a drawn menu");
    let bounds = drawn
        .rows
        .iter()
        .find(|row| row.index == index)
        .map(|row| row.bounds)
        .expect("a drawn row");
    let mut main = h.main_window();
    main.cx.simulate_click(bounds.center(), Modifiers::none());
    main.draw();
    h.settle();
}

/// Catches a structure item that hides in a file that is no test, or that can be chosen
/// there: in a Markdown file it is shown with `쓸 수 없음(테스트 파일이 아님)`, the keys pass over
/// it, a press on it does nothing and no structure editor opens; one press on an item that can
/// be chosen (select all) does it.
#[gpui::test]
fn the_structure_item_of_a_file_that_is_no_test_says_why(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-auth-menu-toml");
    language(&scratch, "ko");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "notes/notes.md";
    scratch.write(
        &scratch.project_path(file),
        "# 메모\n\n둘째 줄\n".as_bytes(),
    );
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    right_click(&mut h, id, 1);
    let items = shown(&h, id);
    assert_eq!(
        items[4],
        (
            "구조 편집".to_owned(),
            Some("쓸 수 없음(테스트 파일이 아님)".to_owned())
        )
    );
    press(&mut h, "down");
    h.main_window().draw();
    assert_eq!(
        frame(&h, id).editor().menu.as_ref().unwrap().active,
        Some(3)
    );
    click_row(&mut h, id, 4);
    assert!(
        menu(&h, id).is_some(),
        "a press on an item that cannot be chosen"
    );
    assert!(h.read(|a, _| a.author_dialog()).is_none());
    click_row(&mut h, id, 3);
    assert!(menu(&h, id).is_none());
    assert!(h.read(|a, _| a.author_dialog()).is_none());
    let selection = frame(&h, id).selection();
    assert_eq!(selection.range(), 0..text(&h, id).as_str().len());
    drop(h);
    scratch.finish();
}

/// The edit menu's and the palette's clipboard commands say the same reasons for the selection
/// and the clipboard, in both languages (BB3-UI F12: before, English only). The clipboard written
/// by another program is what the person sees once the app's window is active again (BB3-UI F11:
/// the availability reads the clipboard once after an activation, not at every menu and palette
/// that asks): written while the window stays active, the menu keeps what it knew; a copy in the
/// app says at once that the clipboard holds text. Catches a reason in one language only, a menu
/// and a palette that disagree, an availability that reads the clipboard at each ask, and a copy
/// of the app that leaves paste off.
#[gpui::test]
fn clipboard_availability_matches_in_edit_menu_and_palette(cx: &mut TestAppContext) {
    use hbs_ui::UiLanguage;

    for (code, lang) in [("en", UiLanguage::English), ("ko", UiLanguage::Korean)] {
        let names = [
            lang.label("Cut", "잘라내기"),
            lang.label("Copy", "복사"),
            lang.label("Paste", "붙여넣기"),
        ];
        let no_selection = Some(lang.label("Unavailable (no selection)", "쓸 수 없음(선택 없음)"));
        let no_text = Some(lang.label(
            "Unavailable (no text on the clipboard)",
            "쓸 수 없음(클립보드에 글 없음)",
        ));
        let prefix = lang.label("Edit: ", "편집: ");
        let scratch = ScratchApp::new(&format!("edit-clipboard-state-{code}"));
        language(&scratch, code);
        let mut h = start_scenario(cx, &scratch, None);
        let file = "tests/boot.hbt";
        scratch.write(&scratch.project_path(file), TEST.as_bytes());
        let id = open(&mut h, &scratch, file, NavTarget::Start);
        let check = |h: &mut AppHarness, expected: [Option<&str>; 3]| {
            let mut main = h.main_window();
            main.draw();
            let head = main.cx.debug_bounds("menu-head-1").unwrap().center();
            main.cx.simulate_click(head, Modifiers::none());
            main.draw();
            let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
            for (name, reason) in names.into_iter().zip(expected) {
                h.read(|_, cx| {
                    let entry = menu
                        .read(cx)
                        .entries()
                        .iter()
                        .find(|entry| entry.label_in(lang).as_ref() == name)
                        .unwrap();
                    assert_eq!(
                        entry.reason_in(lang).map(|s| s.as_ref()),
                        reason,
                        "{code} {name}"
                    );
                    assert_eq!(entry.is_enabled(), reason.is_none());
                });
            }
            h.main_window().key("escape");
            let picker = crate::scenario::palette_query(h, prefix);
            for (name, reason) in names.into_iter().zip(expected) {
                let label = format!("{prefix}{name}");
                h.read(|_, cx| {
                    let item = picker
                        .read(cx)
                        .items()
                        .iter()
                        .find(|item| item.label.as_ref() == label)
                        .unwrap();
                    assert_eq!(item.disabled_reason.as_deref(), reason, "{code} {name}");
                });
            }
            h.main_window().key("escape");
        };
        // Another program writes the clipboard; the person comes back to the app's window.
        let elsewhere = |h: &mut AppHarness, clipboard: &str| {
            h.cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard.into()));
            let mut main = h.main_window();
            main.cx.deactivate_window();
            main.cx.update(|w, _| w.activate_window());
            h.settle();
        };
        for (range, clipboard, expected) in [
            (0..0, "", [no_selection, no_selection, no_text]),
            (0..4, "", [None, None, no_text]),
            (0..0, "sample", [no_selection, no_selection, None]),
        ] {
            select(&mut h, id, range);
            elsewhere(&mut h, clipboard);
            check(&mut h, expected);
        }
        // Emptied while the window stays active: what the app knew stays until it is active
        // again.
        h.cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
        h.settle();
        check(&mut h, [no_selection, no_selection, None]);
        elsewhere(&mut h, "");
        check(&mut h, [no_selection, no_selection, no_text]);
        // A copy in the app (the edit menu's command) holds text at once.
        select(&mut h, id, 0..4);
        let shell = h.read(|a, _| a.shell().unwrap());
        let window = crate::scenario::main_handle(&h);
        let copied = h.cx.update(|cx| {
            window.update(cx, |_, w, cx| {
                shell.update(cx, |s, cx| s.run_command("hbstudio.editor.copy", w, cx))
            })
        });
        assert!(matches!(copied, Ok(Ok(()))), "{code}: {copied:?}");
        h.settle();
        assert_eq!(
            h.cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("uses")
        );
        check(&mut h, [None, None, None]);
        drop(h);
        scratch.finish();
    }
}
