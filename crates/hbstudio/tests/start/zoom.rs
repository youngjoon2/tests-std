//! Whole-window zoom, its persisted settings and command entry points (ADR 0054).
use super::{launch, shell};
use crate::{
    scenario::palette_query,
    support::{AppHarness, ScratchApp},
};
use gpui::{Modifiers, TestAppContext};

fn sizes(h: &mut AppHarness) -> (f32, f32) {
    h.settle();
    h.main_window().draw();
    let shell = shell(h);
    h.read(|_, cx| {
        let metrics = shell.read(cx).frame().metrics.unwrap();
        (metrics.rem_pixels(1.), metrics.content_font_size())
    })
}

#[gpui::test]
fn whole_window_zoom_keys_menu_and_palette_persist_only_the_two_sizes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("zoom-commands");
    let file = scratch.settings_file();
    let original = b"# settings\r\nui_font_size = 14 # ui\r\ncontent_font_size = 15 # code\r\nextra = 'kept'\r\n";
    scratch.write(&file, original);
    let mut h = launch(cx, &scratch);
    assert_eq!(sizes(&mut h), (14., 15.));
    let mut main = h.main_window();
    main.key("ctrl-=");
    assert_eq!(sizes(&mut h), (15., 16.));
    assert_eq!(scratch.read(&file).unwrap(), b"# settings\r\nui_font_size = 15 # ui\r\ncontent_font_size = 16 # code\r\nextra = 'kept'\r\n");
    main.key("ctrl-shift-=");
    assert_eq!(sizes(&mut h), (16., 17.));
    main.key("ctrl--");
    assert_eq!(sizes(&mut h), (15., 16.));

    // Select the actual View menu row, even with another control holding focus.
    let view = main.cx.debug_bounds("menu-head-2").unwrap().center();
    main.cx.simulate_click(view, Modifiers::none());
    main.draw();
    let action = main
        .cx
        .debug_bounds(Box::leak(
            hbs_ui::text_selector("Zoom Out").into_boxed_str(),
        ))
        .unwrap()
        .center();
    main.cx.simulate_click(action, Modifiers::none());
    main.draw();
    assert_eq!(sizes(&mut h), (14., 15.));
    let picker = palette_query(&mut h, "Zoom In");
    assert_eq!(
        h.read(|_, cx| picker.read(cx).items()[0].hint.clone())
            .as_deref(),
        Some("Ctrl+=")
    );
    main.key("enter");
    assert_eq!(sizes(&mut h), (15., 16.));
    let settings = h.read(|a, _| a.models().settings().clone());
    h.cx.update(|cx| settings.update(cx, |s, cx| s.reload(cx)));
    assert_eq!(sizes(&mut h), (15., 16.));

    main.key("ctrl-,");
    h.settle();
    let mut preferences = h.settings_window();
    preferences.draw();
    preferences.key("ctrl-0");
    assert_eq!(sizes(&mut h), (14., 15.));
    let bytes = scratch.read(&file).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.contains("# settings\r\n") && text.contains("extra = 'kept'\r\n"));
    assert!(!text.contains("ui_font_size") && !text.contains("content_font_size"));
    drop(preferences);
    drop(main);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn zoom_at_the_limit_or_with_invalid_appearance_stays_disabled_in_both_entry_points(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("zoom-refusal");
    let file = scratch.settings_file();
    let limit = b"ui_font_size=23\ncontent_font_size=24\n";
    scratch.write(&file, limit);
    let mut h = launch(cx, &scratch);
    assert_eq!(sizes(&mut h), (23., 24.));
    let settings = h.read(|a, _| a.models().settings().clone());
    for (bytes, cause) in [
        (limit.as_slice(), "12 and 24"),
        (
            b"theme_mode='bad'\nui_font_size=17\n".as_slice(),
            "appearance",
        ),
    ] {
        scratch.write(&file, bytes);
        h.cx.update(|cx| settings.update(cx, |s, cx| s.reload(cx)));
        h.settle();
        let mut main = h.main_window();
        main.key("ctrl-=");
        let picker = palette_query(&mut h, "Zoom In");
        let reason = h
            .read(|_, cx| picker.read(cx).items()[0].disabled_reason.clone())
            .unwrap();
        assert!(reason.contains(cause), "{reason}");
        main.key("escape");
        let view = main.cx.debug_bounds("menu-head-2").unwrap().center();
        main.cx.simulate_click(view, Modifiers::none());
        main.draw();
        let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
        let menu_reason = h.read(|_, cx| {
            menu.read(cx)
                .entries()
                .iter()
                .find(|e| e.label() == "확대")
                .unwrap()
                .reason_in(hbs_ui::UiLanguage::English)
                .cloned()
        });
        assert_eq!(menu_reason, Some(reason));
        main.key("escape");
        assert_eq!(scratch.read(&file).as_deref(), Some(bytes));
    }
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn the_run_query_starts_with_the_six_confirmed_commands_in_order(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("palette-run-order");
    let mut h = launch(cx, &scratch);
    let picker = palette_query(&mut h, "run");
    let rows = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .map(|i| i.label.to_string())
            .collect::<Vec<_>>()
    });
    assert_eq!(
        &rows[..6],
        [
            "Run: Start run",
            "Run: Start simulation run",
            "Run: Start bench run",
            "Run: Rerun last",
            "Run: Stop",
            "Run: Show Run and debug"
        ]
    );
    assert!(
        rows.iter()
            .all(|title| title.to_lowercase().contains("run"))
    );
    drop(h);
    scratch.finish();
}
