//! Stored settings and form edits observed through the same entities as both windows.
use crate::scenario::{
    caret_at, focus_view, frame, line_start, open, press, run_title, shell, start_scenario, text,
};
use crate::support::ScratchApp;
use gpui::{Focusable, TestAppContext};
use hbs_workspace::NavTarget;

#[gpui::test]
fn the_form_edits_the_same_source_and_only_the_written_value_changes_on_disk(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-form");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/form.hbt";
    let before = b"uses supply main\r\ntest Form\r\n  main.set voltage=12V limit=1A # keep\r\n";
    let after = b"uses supply main\r\ntest Form\r\n  main.set voltage=13 V limit=1A # keep\r\n";
    scratch.write(&scratch.project_path(file), before);
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    run_title(&mut h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    press(&mut h, "enter");
    h.settle();
    let at = line_start(&text(&h, id), 3) + 2;
    caret_at(&mut h, id, at);
    h.main_window().draw();
    let form = h.read(|assembly, _| assembly.command_view().unwrap());
    let index = h.cx.read(|cx| {
        form.read(cx)
            .frame(cx)
            .fields
            .iter()
            .position(|field| field.name.as_deref() == Some("voltage"))
            .unwrap()
    });
    h.main_window()
        .update(|window, cx| form.update(cx, |form, cx| form.set_field(index, "13 V", window, cx)))
        .unwrap();
    h.main_window().draw();
    assert_eq!(text(&h, id).as_bytes(), before);
    h.main_window()
        .update(|window, cx| form.update(cx, |form, cx| form.apply_field(index, window, cx)))
        .unwrap();
    h.main_window().draw();
    assert_eq!(frame(&h, id).text().unwrap().as_bytes(), after);
    focus_view(&mut h, id);
    press(&mut h, "ctrl-s");
    h.settle();
    assert_eq!(scratch.read(&scratch.project_path(file)).unwrap(), after);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn a_font_write_from_the_settings_window_is_painted_by_both_windows(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("stage3-window-fonts");
    scratch.write(
        &scratch.settings_file(),
        b"ui_font_size = 16\ncontent_font_size = 14\n",
    );
    let mut h = start_scenario(cx, &scratch, None);
    press(&mut h, "ctrl-,");
    h.settle();
    let view = h.read(|assembly, _| assembly.settings_view().unwrap());
    let focus = h.cx.read(|cx| view.focus_handle(cx));
    let mut settings = h.settings_window();
    settings.draw();
    settings.focus(&focus);
    // Three categories (the key editor's came with contract change KEY-C), language and its
    // reset, three theme choices and reset, four depth choices and reset, then the decrement
    // button and UI size field.
    for _ in 0..16 {
        settings.key("tab");
    }
    settings.keys("ctrl-a 2 1 enter");
    h.settle();
    settings.draw();
    h.main_window().draw();
    let main = h.cx.read(|cx| shell(&h).read(cx).frame().metrics.unwrap());
    let second = h.cx.read(|cx| view.read(cx).frame(cx).metrics.unwrap());
    assert_eq!(main.ui_font().value(), 21);
    assert_eq!(main.content_font().value(), 14);
    assert_eq!(second, main);
    assert_eq!(
        scratch.read(&scratch.settings_file()).unwrap(),
        b"ui_font_size = 21\ncontent_font_size = 14\n"
    );
    drop(settings);
    drop(h);
    scratch.finish();
}
