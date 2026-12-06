//! The settings window and the look (`hbstudio.md` 49.5 item 6, 49.9, 49.13, 49.16 "설정 창",
//! "모양"): `ctrl-,` opens the second window, its `escape` closes it alone, closing the main
//! window closes both; `설정 파일 열기` opens `settings.toml` in the main window and its save
//! reads the settings again; the settings' font sizes and theme mode reach the windows, and a
//! value that is not set or not valid is drawn with the default.

use gpui::{ClipboardItem, Focusable, Keystroke, TestAppContext};
use hbs_shell::ShellError;
use hbs_ui::metrics::FontSize;
use hbs_ui::theme::{Theme, ThemeMode};
use hbs_view_settings::SettingsViewEvent;
use hbs_workspace::{SettingKey, SettingState, SettingValue, ThemeModeSetting};
use hbstudio::{COMMAND_OPEN_SETTINGS_FILE, NoticeLevel};

use super::{Log, launch, notices, open, open_project, shell, titles, view_frame};
use crate::support::{AppHarness, ScratchApp};

/// Both new windows read the file's depth and every subsequent settings event.
#[gpui::test]
fn button_depth_reaches_both_windows_and_invalid_raw_is_preserved(cx: &mut TestAppContext) {
    use hbs_ui::{ButtonDepth, UiAppearance};
    use hbs_workspace::ButtonDepthSetting;
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = seen.clone();
    let _subscription = cx.update(|cx| {
        cx.observe_new(
            move |_: &mut UiAppearance, _, cx: &mut gpui::Context<UiAppearance>| {
                sink.borrow_mut().push(cx.entity());
            },
        )
    });
    let scratch = ScratchApp::new("hbstudio-depth");
    scratch.write(&scratch.settings_file(), b"button_depth = 'gradient'\n");
    let mut h = launch(cx, &scratch);
    h.main_window().key("ctrl-,");
    draw_both(&mut h);
    let windows = seen.borrow().clone();
    assert_eq!(windows.len(), 2);
    let depths = |h: &AppHarness| {
        h.cx.read(|cx| {
            windows
                .iter()
                .map(|appearance| appearance.read(cx).snapshot().depth)
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(depths(&h), [ButtonDepth::Gradient; 2]);
    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    for (choice, drawn) in [
        (ButtonDepthSetting::Flat, ButtonDepth::Flat),
        (ButtonDepthSetting::SoftShadow, ButtonDepth::SoftShadow),
        (ButtonDepthSetting::Bevel, ButtonDepth::Bevel),
    ] {
        h.cx.update(|cx| {
            settings.update(cx, |service, cx| {
                service
                    .set(SettingKey::ButtonDepth, SettingValue::Depth(choice), cx)
                    .unwrap()
            })
        });
        draw_both(&mut h);
        assert_eq!(depths(&h), [drawn; 2]);
    }
    scratch.write(&scratch.settings_file(), b"button_depth = 'EXAMPLE'\n");
    h.cx.update(|cx| settings.update(cx, |service, cx| service.reload(cx)));
    draw_both(&mut h);
    assert_eq!(depths(&h), [ButtonDepth::SoftShadow; 2]);
    assert!(matches!(setting(&h, SettingKey::ButtonDepth),
        SettingState::Invalid { raw, fault: hbs_workspace::SettingFault::UnknownDepth }
        if raw.as_ref() == "'EXAMPLE'"));
    drop(h);
    scratch.finish();
}

/// The state of `key` in the settings snapshot.
fn setting(h: &AppHarness, key: SettingKey) -> SettingState {
    h.read(|assembly, cx| {
        assembly.models().settings().read(cx).snapshot().values[key.index()].clone()
    })
}

/// The height of the shell's title bar: 2.25 rem of the UI font (`hbs_shell.md`).
fn title_height(h: &AppHarness) -> f32 {
    h.cx.read(|cx| shell(h).read(cx).layout().title.height)
}

/// The themes the two windows last drew with: the main window's shell and the settings
/// window's view, from their frame records (`hbs_shell.md` 48.20 item 4,
/// `hbs_view_settings.md` 49.17); `None` for a window that is not open or not drawn.
fn themes(h: &AppHarness) -> (Option<Theme>, Option<Theme>) {
    let main = h.cx.read(|cx| shell(h).read(cx).frame().theme);
    let settings = h.read(|assembly, cx| {
        assembly
            .settings_view()
            .and_then(|view| view.read(cx).frame(cx).theme)
    });
    (main, settings)
}

/// Draws both windows after the pending work.
fn draw_both(h: &mut AppHarness) {
    h.settle();
    h.main_window().draw();
    h.settings_window().draw();
}

/// Sets the theme mode through the settings service, as the settings window does.
fn set_mode(h: &mut AppHarness, mode: ThemeModeSetting) {
    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |settings, cx| {
            settings
                .set(SettingKey::ThemeMode, SettingValue::Mode(mode), cx)
                .unwrap()
        })
    });
    draw_both(h);
}

fn settings_windows(h: &AppHarness) -> usize {
    h.cx.windows().len()
}

/// Catches a settings window that is not a second window, does not get focus on its search
/// field, whose `escape` closes the main window too or nothing, or that stays when the main
/// window closes.
#[gpui::test]
fn ctrl_comma_opens_the_settings_window_its_escape_closes_it_alone_and_the_main_close_both(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-settings-window");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-,");
    let window = h.read(|assembly, _| assembly.settings_window()).unwrap();
    assert_eq!(settings_windows(&h), 2);
    let mut settings = h.settings_window();
    settings.draw();
    let view = h.read(|assembly, _| assembly.settings_view()).unwrap();
    let search = settings.update(|_, cx| view.focus_handle(cx));
    assert!(settings.is_focused(&search));
    // A second `ctrl-,` makes the open window active and opens no third one.
    let mut main = h.main_window();
    main.key("ctrl-,");
    assert_eq!(settings_windows(&h), 2);
    assert_eq!(
        h.read(|assembly, _| assembly.settings_window()),
        Some(window)
    );

    h.cx.dispatch_keystroke(window, Keystroke::parse("escape").unwrap());
    h.settle();
    assert_eq!(h.read(|assembly, _| assembly.settings_window()), None);
    assert_eq!(settings_windows(&h), 1);
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());

    let mut main = h.main_window();
    main.key("ctrl-,");
    assert_eq!(settings_windows(&h), 2);
    let log = Log::quit_order(&mut h);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    h.settle();
    assert_eq!(log.take(), ["ui state saved", "quit"]);
    assert_eq!(settings_windows(&h), 0);
    drop(h);
    scratch.finish();
}

/// Catches a field of the settings window whose refused edit or failed paint is shown nowhere
/// (the review's honesty-3), and a level other than 49.19 reading 17's: a refusal the user can
/// act on is a warning, a failed paint an error (package S2-RF-G).
#[gpui::test]
fn a_refused_edit_and_a_failed_paint_in_the_settings_window_are_notices(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-settings-kit");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-,");
    let mut settings = h.settings_window();
    settings.draw();
    assert!(notices(&h).is_empty());
    // A path copied with its line break, pasted into the search field that has focus.
    h.cx.write_to_clipboard(ClipboardItem::new_string(
        "C:\\hbs-fixture\\a.exe\n".to_owned(),
    ));
    settings.key("ctrl-v");
    h.settle();
    // In the default language, English (ADR 0037 A.2), from the kit's paired refusal.
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Warning,
            "Search settings: Input requires a single line".to_owned()
        )]
    );
    // A field that could not draw its text.
    let view = h.read(|assembly, _| assembly.settings_view()).unwrap();
    settings.update(|_, cx| {
        view.update(cx, |_, cx| {
            cx.emit(SettingsViewEvent::RenderFailed([
                "Search settings: EXAMPLE font error".into(),
                "설정 찾기: EXAMPLE 글꼴 오류".into(),
            ]))
        })
    });
    h.settle();
    assert_eq!(
        notices(&h).last(),
        Some(&(
            NoticeLevel::Error,
            "Search settings: EXAMPLE font error".to_owned()
        ))
    );
    drop(settings);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches `설정 파일 열기` that opens another file or no tab, and a saved settings file that
/// the settings do not read again.
#[gpui::test]
fn the_settings_file_opens_as_a_document_and_its_save_reads_the_settings_again(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-settings-file");
    scratch.write(&scratch.settings_file(), b"ui_font_size = 18\n");
    let mut h = launch(cx, &scratch);
    assert_eq!(
        setting(&h, SettingKey::UiFontSize),
        SettingState::Set(SettingValue::Px(18))
    );
    let mut main = h.main_window();
    main.draw();
    let shell = shell(&h);
    let ran: Result<(), ShellError> = main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.run_command(COMMAND_OPEN_SETTINGS_FILE, window, cx)
        })
    });
    assert_eq!(ran, Ok(()));
    h.settle();
    assert_eq!(titles(&h), [("settings.toml".to_owned(), false)]);
    let id = super::document_at(&h, &scratch.settings_file()).unwrap();
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    main.key("ctrl-s");
    assert_eq!(
        scratch.read(&scratch.settings_file()).unwrap(),
        b"xui_font_size = 18\n"
    );
    assert_eq!(setting(&h, SettingKey::UiFontSize), SettingState::Unset);
    assert_eq!(view_frame(&h, id).document(), id);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches font sizes of the settings that do not reach the window (at the start and when
/// they change), and an unset or invalid size that is not drawn with the default.
#[gpui::test]
fn the_settings_font_sizes_reach_the_window_and_invalid_ones_draw_the_default(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-look");
    scratch.write(
        &scratch.settings_file(),
        b"ui_font_size = 20\ncontent_font_size = 18\n",
    );
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let id = open(&mut h, &scratch.project_path("README.md"));
    let mut main = h.main_window();
    main.draw();
    // The title bar is the wide height step (package UXR-VIS).
    assert_eq!(title_height(&h), (32. * 20. / 14_f32).round());
    assert_eq!(view_frame(&h, id).editor().font_size, gpui::px(18.));

    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |settings, cx| {
            settings
                .set(SettingKey::UiFontSize, SettingValue::Px(17), cx)
                .unwrap()
        })
    });
    h.settle();
    main.draw();
    assert_eq!(title_height(&h), (32. * 17. / 14_f32).round());

    // Not valid, then not set: the defaults of `quality-rules.md` 2.
    scratch.write(&scratch.settings_file(), b"ui_font_size = 99\n");
    h.cx.update(|cx| settings.update(cx, |settings, cx| settings.reload(cx)));
    h.settle();
    main.draw();
    assert!(matches!(
        setting(&h, SettingKey::UiFontSize),
        SettingState::Invalid { .. }
    ));
    assert_eq!(title_height(&h), 32.);
    assert_eq!(
        view_frame(&h, id).editor().font_size,
        FontSize::CONTENT_DEFAULT.px()
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a theme mode of the settings that does not reach a window (the stage-wide review's
/// tests-1, package S2-RF-G): `light` and `dark` swapped, a window made with the default mode
/// instead of the settings' (the main window at the start, the settings window when it opens),
/// a change the assembly does not apply to both windows, and a value that is not valid drawn
/// with anything but the default One Dark.
#[gpui::test]
fn the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-theme");
    scratch.write(&scratch.settings_file(), b"theme_mode = \"light\"\n");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    // Explicit system mode still follows the test platform's light window.
    let system = main.update(|window, _| Theme::resolve(ThemeMode::System, window.appearance()));
    assert_eq!(system, Theme::Light, "the test platform's window is light");
    assert_eq!(themes(&h), (Some(Theme::Light), None));
    // The settings window opened while the mode is light.
    main.key("ctrl-,");
    draw_both(&mut h);
    assert_eq!(themes(&h), (Some(Theme::Light), Some(Theme::Light)));

    // Change to dark and back to a nondefault value before invalidating the setting.
    set_mode(&mut h, ThemeModeSetting::Dark);
    assert_eq!(themes(&h), (Some(Theme::Dark), Some(Theme::Dark)));
    set_mode(&mut h, ThemeModeSetting::Light);
    assert_eq!(themes(&h), (Some(Theme::Light), Some(Theme::Light)));

    // Not valid: the default of `quality-rules.md` 2.
    scratch.write(&scratch.settings_file(), b"theme_mode = \"EXAMPLE\"\n");
    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    h.cx.update(|cx| settings.update(cx, |settings, cx| settings.reload(cx)));
    draw_both(&mut h);
    assert!(matches!(
        setting(&h, SettingKey::ThemeMode),
        SettingState::Invalid { .. }
    ));
    assert_eq!(themes(&h), (Some(Theme::Dark), Some(Theme::Dark)));
    drop(main);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn safety_action_reaches_the_application_once_from_each_window(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-safe-settings-window");
    let mut h = launch(cx, &scratch);
    let hits = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = hits.clone();
    h.cx.update(|app| {
        app.on_action(move |_: &hbs_shell::MakeSafe, _| count.set(count.get() + 1));
    });
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-shift-f12");
    assert_eq!(hits.get(), 1);
    main.key("ctrl-,");
    let mut settings = h.settings_window();
    settings.draw();
    let view = h.read(|a, _| a.settings_view()).unwrap();
    let field = settings.update(|_, cx| view.focus_handle(cx));
    assert!(settings.is_focused(&field));
    settings.key("ctrl-shift-f12");
    assert_eq!(hits.get(), 2);
    assert!(settings.is_focused(&field));
    drop(h);
    scratch.finish();
}

/// The same picker keeps its query while the other window switches the display
/// language. A fresh window and the default path must agree with the saved choice.
#[gpui::test]
fn choosing_language_updates_both_open_windows_without_translating_the_query(
    cx: &mut TestAppContext,
) {
    use hbs_ui::picker::PickerContent;
    use hbs_workspace::Language;
    let scratch = ScratchApp::new("hbstudio-live-language");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-,");
    draw_both(&mut h);
    main.key("ctrl-shift-p");
    let shell = shell(&h);
    let picker = main.update(|_, cx| shell.read(cx).palette().unwrap());
    super::type_query(&mut main, &picker, "Tab: Previous tab");
    let labels = |h: &AppHarness| {
        h.read(|assembly, cx| {
            let view = assembly.settings_view().unwrap();
            let category = view.read(cx).frame(cx).categories[0].label.clone();
            let content = picker.read(cx).frame().content;
            let query = picker.read(cx).input().read(cx).value().to_owned();
            (category, content, query)
        })
    };
    assert_eq!(
        labels(&h),
        (
            "Appearance".into(),
            PickerContent::Items,
            "Tab: Previous tab".into()
        )
    );
    let model = h.read(|assembly, _| assembly.models().settings().clone());
    // Since package UXR-TEST (`ux.md` 2.1.2 「두 언어의 제목」) the Korean window finds the
    // English query by the command's English title: the query is kept, the list has its row.
    for (language, category, content) in [
        (Language::Korean, "모양", PickerContent::Items),
        (Language::English, "Appearance", PickerContent::Items),
    ] {
        h.cx.update(|cx| {
            model.update(cx, |settings, cx| {
                settings
                    .set(SettingKey::Language, SettingValue::Language(language), cx)
                    .unwrap()
            })
        });
        draw_both(&mut h);
        assert_eq!(
            labels(&h),
            (category.into(), content, "Tab: Previous tab".into())
        );
    }
    drop(main);
    drop(h);
    scratch.finish();
}
