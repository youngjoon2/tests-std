use super::*;

fn replace_entity(f: &mut Fixture, input: &Entity<TextInput>, text: &str) {
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            let length = input.value().encode_utf16().count();
            input.replace_text_in_range(Some(0..length), text, window, cx);
        });
    });
    f.draw();
}

fn search(f: &mut Fixture, text: &str) {
    f.key("ctrl-f");
    let panel = f.panel();
    let input = f.cx.update(|window, cx| {
        let input = panel.read(cx).search.clone();
        assert!(input.read(cx).focus_handle(cx).is_focused(window));
        input
    });
    replace_entity(f, &input, text);
}

fn visible(f: &mut Fixture) -> Vec<SettingKey> {
    let panel = f.panel();
    f.cx.read(|cx| panel.read(cx).visible.clone())
}

fn font(f: &mut Fixture, index: usize) -> Entity<TextInput> {
    f.select_category(Category::Appearance);
    let panel = f.panel();
    let input = f.cx.read(|cx| panel.read(cx).inputs[index].clone());
    f.cx.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
    f.draw();
    input
}

#[test]
fn categories_search_names_descriptions_case_and_empty_results_are_rendered() {
    let mut f = Fixture::new(Some("{\"unknown_only_marker\":123}"));
    f.command(SettingsCommand::Reload);
    assert_eq!(visible(&mut f), APPEARANCE_KEYS);
    f.select_category(Category::Integration);
    assert_eq!(visible(&mut f), SettingKey::PATHS);
    let sidebar = f.cx.debug_bounds("settings-categories").unwrap();
    let row = f.cx.debug_bounds("settings-row-hilbench_path").unwrap();
    assert!(sidebar.right() <= row.left());
    search(&mut f, "uI");
    assert_eq!(visible(&mut f), [SettingKey::UiFont]);
    assert!(f.cx.debug_bounds("settings-row-ui_font_size").is_some());
    assert!(f.cx.debug_bounds("settings-row-hilbench_path").is_none());
    search(&mut f, "글꼴");
    assert_eq!(
        visible(&mut f),
        [SettingKey::UiFont, SettingKey::ContentFont]
    );
    search(&mut f, "원문 줄 목록");
    assert_eq!(visible(&mut f), [SettingKey::ContentFont]);
    search(&mut f, "cOdEx");
    assert_eq!(
        visible(&mut f),
        [
            SettingKey::CodexNode,
            SettingKey::CodexEntry,
            SettingKey::CodexCli
        ]
    );
    search(&mut f, "unknown_only_marker");
    assert!(visible(&mut f).is_empty());
    assert!(f.cx.debug_bounds("settings-no-results").is_some());
    search(&mut f, "");
    assert_eq!(visible(&mut f), SettingKey::PATHS);
    assert!(f.cx.debug_bounds("settings-no-results").is_none());
    // No Unicode normalization or Hangul decomposition is silently applied.
    search(&mut f, "글꼴");
    assert!(visible(&mut f).is_empty());
    f.key("escape");
    assert_eq!(visible(&mut f), SettingKey::PATHS);
    assert_eq!(f.cx.read(|cx| cx.windows().len()), 1);
    assert_eq!(
        fs::read_to_string(f.sandbox.file()).unwrap(),
        "{\"unknown_only_marker\":123}"
    );
}

#[test]
fn numeric_fields_submit_exact_values_and_model_rejections_without_writing() {
    let mut f = Fixture::new(Some("{}"));
    f.command(SettingsCommand::Reload);
    for (index, key) in [(0, SettingKey::UiFont), (1, SettingKey::ContentFont)] {
        let input = font(&mut f, index);
        replace_entity(&mut f, &input, "18");
        f.key("enter");
        assert_eq!(f.snapshot().font(key), 18);
        assert_eq!(f.snapshot().save, SaveState::Saved);
        let saved = fs::read(f.sandbox.file()).unwrap();
        for (raw, cause) in [
            ("30", "글꼴 크기는 12~24의 JSON 정수여야 함"),
            ("abc", "항목과 값의 종류가 다름"),
        ] {
            replace_entity(&mut f, &input, raw);
            f.key("enter");
            assert_eq!(f.snapshot().font(key), 18);
            assert_eq!(fs::read(f.sandbox.file()).unwrap(), saved);
            let panel = f.panel();
            f.cx.read(|cx| {
                assert_eq!(input.read(cx).value(), raw);
                assert!(
                    panel.read(cx).presentation.items[key.index()]
                        .text
                        .contains(cause)
                );
                assert!(panel.read(cx).summary.text.contains(cause));
            });
            f.key("escape");
            assert_eq!(f.cx.read(|cx| input.read(cx).value().to_owned()), "18");
            assert_eq!(f.cx.read(|cx| cx.windows().len()), 1);
        }
        f.focus_step(key, 1);
        f.key("enter");
        assert_eq!(f.snapshot().font(key), 19);
        f.focus_default(key);
        f.key("enter");
        assert_eq!(f.snapshot().item(key), &ItemState::Empty);
    }
}

fn unknown_values(f: &mut Fixture) -> Vec<(String, String)> {
    f.snapshot()
        .unknown
        .iter()
        .map(|item| (item.key.to_string(), item.raw.to_string()))
        .collect()
}

#[test]
fn every_setting_reset_preserves_unknown_bytes() {
    let mut f = Fixture::new(Some(hbs_project::settings::fixtures::ALL));
    f.command(SettingsCommand::Reload);
    let unknown = unknown_values(&mut f);
    for key in SettingKey::ALL {
        f.focus_default(key);
        f.key("enter");
        assert_eq!(f.snapshot().item(key), &ItemState::Empty, "{}", key.name());
        assert_eq!(unknown_values(&mut f), unknown);
    }
    f.command(SettingsCommand::Reload);
    assert_eq!(unknown_values(&mut f), unknown);
}

#[test]
fn window_escape_menu_and_search_follow_precedence() {
    let mut f = Fixture::new(Some("{}"));
    f.command(SettingsCommand::Reload);
    f.focus_theme();
    f.key("enter");
    let panel = f.panel();
    assert!(f.cx.read(|cx| panel.read(cx).theme.read(cx).is_open()));
    f.key("escape");
    f.cx.update(|window, cx| {
        let menu = panel.read(cx).theme.read(cx);
        assert!(!menu.is_open());
        assert!(menu.focus_handle().is_focused(window));
    });
    assert_eq!(f.cx.read(|cx| cx.windows().len()), 1);
    f.key("enter");
    f.key("ctrl-f");
    f.cx.update(|window, cx| {
        let panel = panel.read(cx);
        assert!(!panel.theme.read(cx).is_open());
        assert!(panel.search.read(cx).focus_handle(cx).is_focused(window));
    });
    f.cx.simulate_keystrokes("escape");
    f.cx.run_until_parked();
    assert!(f.cx.read(|cx| cx.windows().is_empty()));
}

#[test]
fn clean_input_escape_and_ctrl_w_discard_drafts_without_blur_save() {
    for key in ["escape", "ctrl-w"] {
        let mut f = Fixture::new(Some("{}"));
        f.command(SettingsCommand::Reload);
        f.focus_input(0);
        f.replace(0, "C:\\FAKE-ONLY\\draft.exe");
        if key == "escape" {
            f.key("escape");
            let input = f.input(0);
            assert!(f.cx.read(|cx| input.read(cx).value().is_empty()));
            assert_eq!(f.cx.read(|cx| cx.windows().len()), 1);
        }
        f.cx.simulate_keystrokes(key);
        f.cx.run_until_parked();
        assert!(f.cx.read(|cx| cx.windows().is_empty()));
        assert_eq!(fs::read_to_string(f.sandbox.file()).unwrap(), "{}");
    }
    // A blocked file still offers the window keys, without a disabled input
    // consuming Escape before the settings action can see it.
    let mut f = Fixture::new(Some("{bad"));
    f.command(SettingsCommand::Reload);
    f.focus_default(SettingKey::Theme);
    f.cx.simulate_keystrokes("escape");
    f.cx.run_until_parked();
    assert!(f.cx.read(|cx| cx.windows().is_empty()));
}

#[test]
fn composing_enter_escape_and_app_shortcuts_remain_owned_by_the_kit() {
    let mut f = Fixture::new(Some("{}"));
    f.command(SettingsCommand::Reload);
    f.focus_input(0);
    let input = f.input(0);
    f.replace(0, "C:\\FAKE-ONLY\\");
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx)
        });
    });
    f.draw();
    for key in ["enter", "escape", "ctrl-f", "ctrl-w"] {
        f.key(key);
        assert_eq!(f.cx.read(|cx| cx.windows().len()), 1);
        assert_eq!(fs::read_to_string(f.sandbox.file()).unwrap(), "{}");
        f.cx.update(|window, cx| {
            assert_eq!(input.read(cx).composition(), Some("한"));
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
        });
    }
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "한.exe", window, cx)
        });
    });
    f.draw();
    f.key("enter");
    assert!(
        fs::read_to_string(f.sandbox.file())
            .unwrap()
            .contains("한.exe")
    );
}

#[test]
fn warning_banner_keeps_errors_visible_outside_their_category() {
    let mut f = Fixture::new(Some("{\"theme\":\"Dark\",\"ui_font_size\":30}"));
    f.command(SettingsCommand::Reload);
    f.select_category(Category::Integration);
    let panel = f.panel();
    f.cx.read(|cx| {
        let panel = panel.read(cx);
        for expected in ["Dark", "30", "이 버전이 모르는 값", "기본값으로 그림"] {
            assert!(panel.summary.text.contains(expected));
        }
    });
    assert!(f.cx.debug_bounds("settings-warning").is_some());
    f.sandbox.write("{bad");
    f.command(SettingsCommand::Reload);
    f.cx.read(|cx| {
        let panel = panel.read(cx);
        assert!(!panel.presentation.editable);
        assert!(panel.summary.text.contains("깨진 설정 파일"));
        assert!(panel.summary.text.contains("{bad"));
    });
    let mut missing = Fixture::with_location_error(None, true);
    missing.command(SettingsCommand::Reload);
    let panel = missing.panel();
    assert!(
        missing
            .cx
            .read(|cx| panel.read(cx).summary.text.contains("위치를 알 수 없음"))
    );
    missing.choose_theme(SettingsTheme::Light);
    missing.cx.read(|cx| {
        let text = &panel.read(cx).summary.text;
        assert!(text.contains("저장 안 됨"));
        assert!(text.contains("FAKE settings location unavailable"));
    });
}

#[test]
fn pointer_reset_and_step_after_a_draft_are_ordered_before_deferred_blur() {
    for (reset, composing) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut f = Fixture::new(Some("{}"));
        f.command(SettingsCommand::Reload);
        let input = font(&mut f, 0);
        if composing {
            f.cx.update(|window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(Some(0..2), "18", Some(2..2), window, cx);
                });
            });
            f.draw();
            f.cx.read(|cx| {
                assert_eq!(input.read(cx).value(), "16");
                assert_eq!(input.read(cx).composition(), Some("18"));
            });
        } else {
            replace_entity(&mut f, &input, "18");
        }
        assert_eq!(fs::read_to_string(f.sandbox.file()).unwrap(), "{}");
        let selector = if reset {
            "settings-default-1-label"
        } else {
            "font-step-1-label"
        };
        let position =
            f.cx.debug_bounds(selector)
                .expect("the visible button label identifies its pointer target")
                .center();
        f.cx.update(|window, cx| {
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
            // Dispatch both TestPlatform events in one update. simulate_click
            // pumps the executor between events; this intentionally allows no
            // paint/blur callback (including the kit's composition commit)
            // between mouse-down focus and click action.
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    modifiers: gpui::Modifiers::none(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    modifiers: gpui::Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        });
        f.draw();
        assert!(f.cx.read(|cx| input.read(cx).composition().is_none()));
        if reset {
            assert_eq!(f.snapshot().item(SettingKey::UiFont), &ItemState::Empty);
            assert_eq!(f.snapshot().font(SettingKey::UiFont), 16);
            assert!(
                !fs::read_to_string(f.sandbox.file())
                    .unwrap()
                    .contains("ui_font_size")
            );
        } else {
            assert_eq!(
                f.snapshot().item(SettingKey::UiFont),
                &ItemState::Value(SettingValue::Font(19))
            );
            assert_eq!(f.snapshot().save, SaveState::Saved);
        }
        // A further paint must not let the pending blur restore the old draft.
        f.draw();
        f.command(SettingsCommand::Reload);
        assert_eq!(
            f.snapshot().font(SettingKey::UiFont),
            if reset { 16 } else { 19 }
        );
    }
}
