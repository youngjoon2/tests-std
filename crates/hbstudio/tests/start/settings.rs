//! The settings window and the look (`hbstudio.md` 49.5 item 6, 49.9, 49.13, 49.16 "설정 창",
//! "모양"): `ctrl-,` opens the second window, its `escape` closes it alone, closing the main
//! window closes both; `설정 파일 열기` opens `settings.toml` in the main window and its save
//! reads the settings again; the settings' font sizes reach the window, and a value that is
//! not set or not valid is drawn with the default.

use gpui::{ClipboardItem, Focusable, Keystroke, TestAppContext};
use hbs_shell::ShellError;
use hbs_ui::metrics::FontSize;
use hbs_view_settings::SettingsViewEvent;
use hbs_workspace::{SettingKey, SettingState, SettingValue};
use hbstudio::{COMMAND_OPEN_SETTINGS_FILE, NoticeLevel};

use super::{Log, launch, notices, open, open_project, shell, titles, view_frame};
use crate::support::{AppHarness, ScratchApp};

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
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Warning,
            "설정 찾기: 줄바꿈은 넣을 수 없음".to_owned()
        )]
    );
    // A field that could not draw its text.
    let view = h.read(|assembly, _| assembly.settings_view()).unwrap();
    settings.update(|_, cx| {
        view.update(cx, |_, cx| {
            cx.emit(SettingsViewEvent::RenderFailed(
                "설정 찾기: EXAMPLE 글꼴 오류".into(),
            ))
        })
    });
    h.settle();
    assert_eq!(
        notices(&h).last(),
        Some(&(
            NoticeLevel::Error,
            "설정 찾기: EXAMPLE 글꼴 오류".to_owned()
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
    assert_eq!(title_height(&h), 2.25 * 20.);
    assert_eq!(view_frame(&h, id).editor().font_size, gpui::px(18.));

    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |settings, cx| {
            settings
                .set(SettingKey::UiFontSize, SettingValue::Px(14), cx)
                .unwrap()
        })
    });
    h.settle();
    main.draw();
    assert_eq!(title_height(&h), 2.25 * 14.);

    // Not valid, then not set: the defaults of `quality-rules.md` 2.
    scratch.write(&scratch.settings_file(), b"ui_font_size = 99\n");
    h.cx.update(|cx| settings.update(cx, |settings, cx| settings.reload(cx)));
    h.settle();
    main.draw();
    assert!(matches!(
        setting(&h, SettingKey::UiFontSize),
        SettingState::Invalid { .. }
    ));
    assert_eq!(title_height(&h), 2.25 * FontSize::UI_DEFAULT.pixels());
    assert_eq!(
        view_frame(&h, id).editor().font_size,
        FontSize::CONTENT_DEFAULT.px()
    );
    drop(main);
    drop(h);
    scratch.finish();
}
