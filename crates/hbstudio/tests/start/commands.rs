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
    COMMAND_OPEN_SETTINGS_FILE, COMMAND_RESCAN, UNAVAILABLE_NO_FOLDER,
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

/// Exercises the real title-bar headings, arrow-key traversal, nested choices and in-app Help.
#[gpui::test]
fn the_seven_menus_fit_and_help_opens_in_the_current_window(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("menu-bar-help");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
    main.draw();
    let settings = h.read(|a, _| a.models().settings().clone());
    for (model, kit) in [
        (
            hbs_workspace::Language::English,
            hbs_ui::UiLanguage::English,
        ),
        (hbs_workspace::Language::Korean, hbs_ui::UiLanguage::Korean),
    ] {
        h.cx.update(|cx| {
            settings.update(cx, |s, cx| {
                s.set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(model),
                    cx,
                )
            })
        })
        .unwrap();
        h.settle();
        main.draw();
        let mut previous_right = None;
        for (i, (title, _)) in hbstudio::MENU.iter().enumerate() {
            let selector: &'static str = Box::leak(format!("menu-head-{i}").into_boxed_str());
            let label_selector: &'static str =
                Box::leak(format!("menu-head-text-{i}").into_boxed_str());
            let text: &'static str =
                Box::leak(hbs_ui::text_selector(title.text(kit)).into_boxed_str());
            let head = main.cx.debug_bounds(selector).unwrap();
            let label = main.cx.debug_bounds(label_selector).unwrap();
            assert!(main.cx.debug_bounds(text).is_some(), "{title:?} {kit:?}");
            // Both edges reserve the 9-DIP inset and the one-DIP focus border.
            assert!(
                (label.left() - head.left() - gpui::px(10.)).abs() < gpui::px(1.),
                "{title:?} at {kit:?}: left inset"
            );
            assert!(
                (head.right() - label.right() - gpui::px(10.)).abs() < gpui::px(1.),
                "{title:?} at {kit:?}: right inset"
            );
            if let Some(right) = previous_right {
                let gap: gpui::Pixels = head.left() - right;
                assert!(
                    (gap - gpui::px(2.)).abs() < gpui::px(1.),
                    "{title:?} at {kit:?}: {gap:?}"
                );
            }
            previous_right = Some(head.right());
        }
    }
    main.key("ctrl-alt-m");
    assert_eq!(
        h.read(|_, cx| menu.read(cx).entries()[6].shortcut().map(str::to_owned)),
        Some("Ctrl+S".into())
    );
    assert_eq!(
        h.read(|_, cx| menu.read(cx).entries()[9].shortcut().map(str::to_owned)),
        Some("Ctrl+,".into())
    );
    main.key("left"); // File wraps left to Help.
    main.key("enter");
    assert!(
        matches!(overlay(&h), Some(ShellOverlay::Prompt { id }) if id.as_ref() == "hbstudio.help.shortcuts")
    );
    main.key("escape");
    main.key("ctrl-alt-m"); // Restores Help, with shortcuts selected.
    main.key("down");
    main.key("enter");
    assert!(
        matches!(overlay(&h), Some(ShellOverlay::Prompt { id }) if id.as_ref() == "hbstudio.help.about")
    );
    main.key("escape");
    main.key("ctrl-shift-p");
    let palette = h.read(|a, cx| a.shell().unwrap().read(cx).palette().unwrap());
    h.read(|_, cx| {
        let rows = palette.read(cx).items();
        let entries = menu.read(cx).entries();
        let targets = hbstudio::fixtures::part1::expected_menu()
            .into_iter()
            .flat_map(|(_, items)| items);
        for (entry, (_, target)) in entries.iter().zip(targets) {
            let command = match target {
                hbstudio::MenuTarget::Command(id) => *id,
                hbstudio::MenuTarget::Recent => hbstudio::COMMAND_OPEN_RECENT,
                hbstudio::MenuTarget::Exports => continue,
            };
            let item = rows.iter().find(|i| i.id.as_ref() == command).unwrap();
            assert_eq!(entry.shortcut(), item.hint.as_deref(), "{command}");
            assert_eq!(
                entry.is_enabled(),
                item.disabled_reason.is_none(),
                "{command}"
            );
            if let Some(reason) = &item.disabled_reason {
                assert!(
                    entry.reason_in(hbs_ui::UiLanguage::Korean) == Some(reason),
                    "{command}: {reason}"
                );
            }
        }
    });
    main.key("escape");
    open_project(&mut h, &scratch);
    main.draw();
    let recent = h.read(|_, cx| {
        menu.read(cx).entries()[5]
            .children()
            .iter()
            .map(|c| c.label().to_owned())
            .collect::<Vec<_>>()
    });
    assert_eq!(recent, [scratch.project_root().display().to_string()]);
    let exports = h.read(|_, cx| {
        menu.read(cx)
            .entries()
            .iter()
            .find(|item| item.label() == "기록 내보내기")
            .unwrap()
            .children()
            .iter()
            .map(|e| {
                (
                    e.label_in(hbs_ui::UiLanguage::English).to_string(),
                    e.is_enabled(),
                    e.reason_in(hbs_ui::UiLanguage::English).cloned(),
                )
            })
            .collect::<Vec<_>>()
    });
    assert!(exports.iter().all(|(_, enabled, _)| !enabled));
    for ((label, _, reason), format) in exports.iter().zip(["CSV", "JUnit XML", "Line CSV"]) {
        assert!(
            label == format
                && reason
                    .as_ref()
                    .is_some_and(|r| r.starts_with("Unavailable")),
            "{label}"
        );
    }
    drop(main);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn bench_page_opens_the_chosen_file_and_is_unavailable_before_a_choice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("menu-bench-page");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let mut main = h.main_window();
    main.draw();
    let id = "hbstudio.bench.page";
    assert!(matches!(
        run(&h, &mut main, id),
        Err(ShellError::Unavailable { .. })
    ));
    let path = scratch.project_path("desk1.bench.toml");
    scratch.write(&path, b"schema = 1\nname = 'desk1'\n");
    let model = h.read(|a, _| a.models().context().clone());
    h.cx.update(|cx| {
        model.update(cx, |context, cx| {
            context.set(None, Some(path.as_path().into()), None, cx)
        })
    });
    h.settle();
    let head = main.cx.debug_bounds("menu-head-5").unwrap().center();
    main.cx.simulate_click(head, gpui::Modifiers::none());
    main.draw();
    let page = main
        .cx
        .debug_bounds(Box::leak(
            hbs_ui::text_selector("Bench page").into_boxed_str(),
        ))
        .unwrap();
    main.cx
        .simulate_click(page.center(), gpui::Modifiers::none());
    h.settle();
    assert!(
        super::titles(&h)
            .iter()
            .any(|(name, _)| name == "desk1.bench.toml")
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// The open row must fit its actual glyphs and its shortcut. Hover moves between
/// groups without another click; divider lines occupy no selectable row.
#[gpui::test]
fn the_open_menu_rows_fit_both_languages_and_hover_switches_sections(cx: &mut TestAppContext) {
    use gpui::{Modifiers, TextRun, font, px, size};
    use hbs_ui::UiLanguage;
    use hbs_workspace::{Language, SettingKey, SettingValue};

    // The headless Windows test platform's default text shaper has no glyphs.
    let platform = gpui_platform::current_platform(false);
    let cx =
        TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, platform.text_system());
    let scratch = ScratchApp::new("menu-popup-labels");
    let mut h = launch(&cx, &scratch);
    let mut main = h.main_window();
    main.cx.simulate_resize(size(px(1280.), px(800.)));
    let shell = shell(&h);
    let settings = h.read(|a, _| a.models().settings().clone());
    let menu = h.read(|_, cx| shell.read(cx).menu());
    let dividers: [&[usize]; 7] = [
        &[2, 5, 8, 10],
        &[1, 4, 6],
        &[1, 5, 9, 14, 16],
        // Package UXR-RUN: `디버그 없이 실행` first in Run; `디버그 시작` and `계획 재생`, then a
        // divider, first in Debug. Package UXR-TEST: `커서의 테스트 실행` second and `실패한 것만
        // 다시 실행` after `마지막 실행 다시` in Run, `커서의 테스트 디버그` second in Debug.
        &[7],
        &[2, 7],
        // Package UXR-W3H: `장비 더하기…` second in Bench.
        &[4, 9],
        &[],
    ];
    for (model, language) in [
        (Language::English, UiLanguage::English),
        (Language::Korean, UiLanguage::Korean),
    ] {
        h.cx.update(|cx| {
            settings.update(cx, |s, cx| {
                s.set(SettingKey::Language, SettingValue::Language(model), cx)
            })
        })
        .unwrap();
        h.settle();
        main.draw();
        let metrics = h.read(|_, cx| shell.read(cx).frame().metrics.unwrap());
        let mut start = 0;
        for (i, (_, items)) in hbstudio::MENU.iter().enumerate() {
            let head = Box::leak(format!("menu-head-{i}").into_boxed_str());
            let center = main.cx.debug_bounds(head).unwrap().center();
            if i == 0 {
                main.cx.simulate_click(center, Modifiers::none());
            } else {
                main.cx.simulate_mouse_move(center, None, Modifiers::none());
            }
            main.draw();
            let popup = main.cx.debug_bounds("menu-popup").expect("open menu group");
            let entries =
                h.read(|_, cx| menu.read(cx).entries()[start..start + items.len()].to_vec());
            for (row, entry) in entries.iter().enumerate() {
                let words = entry.label_in(language);
                let selector = Box::leak(hbs_ui::text_selector(words).into_boxed_str());
                let label = main
                    .cx
                    .debug_bounds(selector)
                    .unwrap_or_else(|| panic!("{words}"));
                let mut text_width = |text: gpui::SharedString, size| {
                    main.update(|w, _| {
                        w.text_system()
                            .shape_line(
                                text.clone(),
                                px(size),
                                &[TextRun {
                                    len: text.len(),
                                    font: font(hbs_ui::metrics::FONT_FAMILY),
                                    ..Default::default()
                                }],
                                None,
                            )
                            .width
                    })
                };
                let measured = text_width(words.clone(), metrics.ui_font_size());
                assert!(
                    label.size.width + px(1.) >= measured
                        && label.left() >= popup.left()
                        && label.right() <= popup.right(),
                    "{words}: {label:?} / {measured:?}"
                );
                if let Some(key) = entry
                    .reason_in(language)
                    .map(|reason| reason.as_ref())
                    .or(entry.shortcut())
                {
                    let key_width = text_width(key.to_owned().into(), metrics.secondary_size());
                    let selector = Box::leak(format!("menu-note:{words}:{key}").into_boxed_str());
                    let hint = main.cx.debug_bounds(selector).unwrap();
                    assert!(
                        hint.size.width + px(1.) >= key_width
                            && label.right() <= hint.left() + px(1.)
                            && hint.right() <= popup.right(),
                        "{words} / {key}"
                    );
                }
                let divider = Box::leak(format!("menu-divider-{row}").into_boxed_str());
                assert_eq!(
                    main.cx.debug_bounds(divider).is_some(),
                    dividers[i].contains(&row),
                    "{i}/{row}"
                );
            }
            start += items.len();
        }
        main.key("escape");
    }
    drop(main);
    drop(h);
    scratch.finish();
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

/// The label of the menu's entry `index` in `lang`, and whether it can be chosen.
fn menu_entry(
    h: &AppHarness,
    index: usize,
    lang: hbs_ui::UiLanguage,
) -> (String, bool, Option<String>) {
    let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
    h.read(|_, cx| {
        let entry = &menu.read(cx).entries()[index];
        (
            entry.label_in(lang).to_string(),
            entry.is_enabled(),
            entry.reason_in(lang).map(ToString::to_string),
        )
    })
}

/// Catches a menu entry that does not run its command, or one that cannot run drawn as if it
/// could. With no document tab Save is disabled with the shell's own reason. Keyboard
/// navigation in File skips it and Settings opens its registered window.
#[gpui::test]
fn a_menu_entry_runs_its_command_and_a_refusal_is_a_notice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-menu");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    assert_eq!(
        menu_entry(&h, 6, hbs_ui::UiLanguage::Korean),
        (
            "저장".to_owned(),
            false,
            Some(format!(
                "쓸 수 없음({})",
                hbs_shell::UNAVAILABLE_NO_DOCUMENT_TAB
            ))
        )
    );
    let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
    main.key("ctrl-alt-m");
    for _ in 0..13 {
        let active = h.read(|_, cx| menu.read(cx).active_index());
        assert_ne!(active, Some(6), "disabled Save entered the keyboard order");
        if active == Some(9) {
            break;
        }
        main.key("down");
    }
    assert_eq!(h.read(|_, cx| menu.read(cx).active_index()), Some(9));
    main.key("enter");
    assert!(h.read(|assembly, _| assembly.settings_window()).is_some());
    assert_eq!(notices(&h), []);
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
    assert_eq!(
        menu_entry(&h, 6, hbs_ui::UiLanguage::English),
        (
            "Save".to_owned(),
            false,
            Some("Unavailable (no open document tab)".to_owned())
        )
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
        menu_entry(&h, 6, hbs_ui::UiLanguage::Korean),
        (
            "저장".to_owned(),
            false,
            Some("쓸 수 없음(열린 문서 탭 없음)".to_owned())
        )
    );
    drop(main);
    drop(h);
    scratch.finish();
}
