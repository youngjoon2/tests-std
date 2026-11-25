//! FR-UXA-1: the safety key is a dedicated key no text field swallows (`ux.md` 2.2, 7.1), also
//! while it composes Hangul. Ctrl+S, the other key that passes the composing protection, is
//! `start::close::save_includes_a_pending_hangul_syllable`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{EntityInputHandler, TestAppContext};

use crate::start::{launch, open, open_project, shell};
use crate::support::{AppHarness, ScratchApp};

/// Counts the runs of the safety action in the application.
fn count_make_safe(h: &mut AppHarness) -> Rc<Cell<u32>> {
    let hits = Rc::new(Cell::new(0));
    let count = hits.clone();
    h.cx.update(|app| {
        app.on_action(move |_: &hbs_shell::MakeSafe, _| count.set(count.get() + 1));
    });
    hits
}

/// Catches the kit's composing protection taking the safety key: with a syllable composed in
/// the source editor and then in the palette's query field, Ctrl+Shift+F12 runs the safety
/// action once each time. Before FX-UI1 the protection bound it to `NoAction` in the composing
/// context and it ran 0 times.
#[gpui::test]
fn the_safety_key_runs_while_the_editor_or_the_palette_composes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-safety-composing");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let id = open(&mut h, &scratch.project_path("README.md"));
    let hits = count_make_safe(&mut h);
    let editor = h.read(|assembly, cx| {
        let tab = assembly.tab_of(id).unwrap();
        let view = assembly.source_view(&tab).unwrap();
        hbs_view_source::fixtures::widget::editor_of(view.read(cx))
    });
    let mut main = h.main_window();
    main.draw();
    main.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx);
        })
    });
    assert!(main.update(|_, cx| editor.read(cx).composition().is_some()));
    assert!(!main.key("ctrl-shift-f12"));
    assert_eq!(hits.get(), 1);
    // The composition is the user's: the key did not drop it.
    assert!(main.update(|_, cx| editor.read(cx).composition().is_some()));
    main.update(|window, cx| editor.update(cx, |editor, cx| editor.unmark_text(window, cx)));
    main.draw();
    main.key("ctrl-shift-p");
    let shell = shell(&h);
    let picker = main
        .update(|_, cx| shell.read(cx).palette())
        .expect("the palette");
    let input = main.update(|_, cx| picker.read(cx).input());
    main.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "안", Some(1..1), window, cx);
        })
    });
    assert!(main.update(|_, cx| input.read(cx).composition().is_some()));
    assert!(!main.key("ctrl-shift-f12"));
    assert_eq!(hits.get(), 2);
    drop(main);
    drop(h);
    scratch.finish();
}
