//! Commands and the menu (`hbstudio.md` 49.11, 49.16 "명령과 메뉴"): every row of `COMMANDS`
//! is registered with its title (not that nothing else is: package S2-G10 adds four, plan
//! G-16), a command that cannot run now is listed with its reason, and a menu entry runs its
//! command and a refusal is a notice.

use gpui::{SharedString, TestAppContext};
use hbs_shell::{FILE_FINDER, OneLine, SETTINGS_OPEN, ShellError, ShellOverlay};
use hbs_ui::picker::{Picker, PickerEvent};
use hbs_workspace::{FolderError, KnownFolder};
use hbstudio::{
    AppInputs, COMMAND_CLOSE_WINDOW, COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE,
    COMMAND_OPEN_SETTINGS_FILE, COMMAND_RESCAN, NoticeLevel, UNAVAILABLE_NO_FOLDER,
    UNAVAILABLE_NO_SETTINGS_FILE, UNAVAILABLE_NO_SETTINGS_FOLDER,
    fixtures::part1::expected_commands,
};

use super::{Log, launch, notices, open, open_project, overlay, press, shell, titles, type_query};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// What `run_command` answers for `id` in the main window.
fn run(h: &AppHarness, main: &mut WindowDriver, id: &str) -> Result<(), ShellError> {
    let shell = shell(h);
    main.update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)))
}

fn unavailable(id: &str, reason: &str) -> Result<(), ShellError> {
    Err(ShellError::Unavailable {
        id: SharedString::from(id.to_owned()),
        reason: OneLine::new(reason.to_owned()).unwrap(),
    })
}

/// Catches a row of `COMMANDS` that is not registered, is registered under another title, or
/// whose title chooses another command; and, on the way, a command that does not do what its
/// row says.
#[gpui::test]
fn every_command_is_registered_with_its_title(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-commands");
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'\nui_font_size = 16\n",
    );
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    let log = Log::quit_order(&mut h);
    for (id, title) in expected_commands() {
        let mut main = h.main_window();
        main.draw();
        main.key("ctrl-shift-p");
        let shell = shell(&h);
        let picker: gpui::Entity<Picker> = main.update(|_, cx| shell.read(cx).palette().unwrap());
        type_query(&mut main, &picker, title);
        let events = h.record::<Picker, PickerEvent>(&picker);
        if id == COMMAND_CLOSE_WINDOW {
            // Nothing is unsaved: the window goes away with the quit, so nothing draws after.
            press(&mut h, "enter");
        } else {
            main.key("enter");
        }
        let confirmed: Vec<SharedString> = events
            .take()
            .into_iter()
            .filter_map(|event| match event {
                PickerEvent::Confirmed { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(confirmed, [SharedString::from(id)], "{title}");
        if id == COMMAND_CLOSE_WINDOW {
            break;
        }
        main.draw();
        match id {
            FILE_FINDER => {
                assert!(matches!(overlay(&h), Some(ShellOverlay::Finder { .. })));
                main.key("escape");
            }
            SETTINGS_OPEN => {
                assert!(h.read(|assembly, _| assembly.settings_window()).is_some());
            }
            COMMAND_OPEN_SETTINGS_FILE => {
                assert!(titles(&h).iter().any(|(title, _)| title == "settings.toml"));
            }
            COMMAND_EDITOR_FIND | COMMAND_EDITOR_REPLACE => {
                let tab = super::active_tab(&h).unwrap();
                let find_bar = h.read(|assembly, cx| {
                    assembly
                        .source_view(&tab)
                        .unwrap()
                        .read(cx)
                        .frame(cx)
                        .editor()
                        .find_bar
                });
                assert!(find_bar.is_some(), "{title}");
                main.key("escape");
            }
            _ => {}
        }
    }
    // The last row, `창: 닫기`, closed the window: nothing is unsaved, so the app quit.
    h.settle();
    assert_eq!(expected_commands().last().unwrap().0, COMMAND_CLOSE_WINDOW);
    assert_eq!(log.take(), ["ui state saved", "quit"]);
    drop(h);
    scratch.finish();
}

/// Catches a command that runs when it cannot, or that is refused without its reason
/// (`ux.md` 2.1.2), and a `ctrl-p` that opens a finder with no folder.
#[gpui::test]
fn commands_that_cannot_run_now_say_why(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-unavailable");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    assert_eq!(
        run(&h, &mut main, COMMAND_RESCAN),
        unavailable(COMMAND_RESCAN, UNAVAILABLE_NO_FOLDER)
    );
    assert_eq!(
        run(&h, &mut main, FILE_FINDER),
        unavailable(FILE_FINDER, UNAVAILABLE_NO_FOLDER)
    );
    for id in [COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE] {
        assert_eq!(
            run(&h, &mut main, id),
            unavailable(id, hbs_shell::UNAVAILABLE_NO_DOCUMENT_TAB)
        );
    }
    assert_eq!(
        run(&h, &mut main, COMMAND_OPEN_SETTINGS_FILE),
        unavailable(COMMAND_OPEN_SETTINGS_FILE, UNAVAILABLE_NO_SETTINGS_FILE)
    );
    main.key("ctrl-p");
    assert_eq!(overlay(&h), None);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches the settings file command that can run while the settings folder is not known.
#[gpui::test]
fn the_settings_file_cannot_be_opened_without_its_folder(cx: &mut TestAppContext) {
    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 2,
        message: "EXAMPLE".to_owned(),
    };
    let mut h = AppHarness::start(cx, AppInputs::new(Err(error))).unwrap();
    h.settle();
    let mut main = h.main_window();
    main.draw();
    assert_eq!(
        run(&h, &mut main, COMMAND_OPEN_SETTINGS_FILE),
        unavailable(COMMAND_OPEN_SETTINGS_FILE, UNAVAILABLE_NO_SETTINGS_FOLDER)
    );
}

/// Catches a menu entry that does not run its command, or a refusal of it that is not a
/// notice with the entry's name and the reason.
#[gpui::test]
fn a_menu_entry_runs_its_command_and_a_refusal_is_a_notice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-menu");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    // `저장` (the third entry) with no document tab: the shell's command refuses.
    main.key("ctrl-alt-m");
    main.key("down");
    main.key("down");
    main.key("enter");
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Warning,
            format!(
                "저장: 쓸 수 없음({})",
                hbs_shell::UNAVAILABLE_NO_DOCUMENT_TAB
            )
        )]
    );
    // `설정` (the fourth entry) opens the settings window.
    let main_id = super::main_handle(&h);
    let mut main = WindowDriver::new(main_id, &h.cx);
    main.draw();
    main.key("ctrl-alt-m");
    for _ in 0..3 {
        main.key("down");
    }
    main.key("enter");
    assert!(h.read(|assembly, _| assembly.settings_window()).is_some());
    drop(main);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window(
    cx: &mut TestAppContext,
) {
    use hbs_workspace::{Language, SettingKey, SettingValue};
    let scratch = ScratchApp::new("menu-save-language");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-alt-m");
    main.key("down");
    main.key("down");
    main.key("enter");
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Warning,
            "Save: Unavailable (No open document tab)".into()
        )]
    );
    let settings = h.read(|a, _| a.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |model, cx| {
            model
                .set(
                    SettingKey::Language,
                    SettingValue::Language(Language::Korean),
                    cx,
                )
                .unwrap()
        })
    });
    h.settle();
    main.draw();
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Warning,
            "저장: 쓸 수 없음(열린 문서 탭 없음)".into()
        )]
    );
    main.key("ctrl-alt-m");
    main.key("down");
    main.key("down");
    main.key("enter");
    assert_eq!(
        notices(&h).last().unwrap().1,
        "저장: 쓸 수 없음(열린 문서 탭 없음)"
    );
    drop(main);
    drop(h);
    scratch.finish();
}
