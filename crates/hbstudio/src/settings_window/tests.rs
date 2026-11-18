// These tests share assembly_tests' product-startup fixture. All windows and
// events belong to GPUI TestPlatform; no desktop window or input is used.
use super::*;

#[gpui::test]
async fn settings_clean_keys_close_only_settings_and_clear_the_retained_handle(
    cx: &mut TestAppContext,
) {
    let test = Test::new(cx, Some("{}"), false).await;
    for key in ["escape", "ctrl-w"] {
        let handle = test.open_settings(cx);
        let mut settings = VisualTestContext::from_window(handle.into(), cx);
        settings.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(cx.windows(), vec![test.main.into()], "{key}");
        assert!(cx.read(|cx| cx.global::<Studio>().settings_window.is_none()));
        assert!(handle.read_with(cx, |_, _| ()).is_err());
        assert_eq!(test.quit.get(), 0);
    }
}

#[gpui::test]
async fn settings_search_shortcut_returns_to_search_and_ctrl_comma_remains_inert(
    cx: &mut TestAppContext,
) {
    let test = Test::new(cx, Some("{}"), false).await;
    let handle = test.open_settings(cx);
    let mut settings = VisualTestContext::from_window(handle.into(), cx);
    settings.simulate_keystrokes("tab");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    let search_focus = settings.update(|window, cx| window.focused(cx).unwrap());
    // From search, pass the three categories and open the theme menu.
    settings.simulate_keystrokes("tab tab tab tab enter");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    settings.update(|window, _| assert!(!search_focus.is_focused(window)));
    settings.simulate_keystrokes("ctrl-f");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    settings.update(|window, _| assert!(search_focus.is_focused(window)));
    settings.simulate_input("FAKE_UNMATCHED_SETTING");
    settings.update(|window, cx| window.draw(cx).clear(cx));
    assert!(settings.debug_bounds("settings-no-results").is_some());

    // An accidental Shell binding here would reload these new disk values.
    test.write(r#"{"theme":"dark","ui_font_size":20}"#);
    settings.simulate_keystrokes("ctrl-,");
    cx.run_until_parked();
    test.assert_appearance(cx, ThemeMode::System, 16);
    assert_eq!(cx.windows().len(), 2);
    assert_eq!(
        cx.read(|cx| cx.global::<Studio>().settings_window),
        Some(handle)
    );
    settings.update(|window, _| assert!(search_focus.is_focused(window)));
}

#[gpui::test]
async fn settings_escape_cancels_path_draft_before_closing_and_ctrl_w_discards_it(
    cx: &mut TestAppContext,
) {
    let test = Test::new(cx, Some("{}"), false).await;
    for key in ["escape", "ctrl-w"] {
        let handle = test.open_settings(cx);
        let mut settings = VisualTestContext::from_window(handle.into(), cx);
        settings.simulate_keystrokes("tab tab tab enter");
        settings.update(|window, cx| window.draw(cx).clear(cx));
        settings.simulate_keystrokes("tab tab");
        settings.simulate_input("C:\\FAKE-ONLY\\unconfirmed.exe");
        settings.update(|window, cx| window.draw(cx).clear(cx));
        settings.simulate_keystrokes(key);
        cx.run_until_parked();
        if key == "escape" {
            assert_eq!(cx.windows().len(), 2, "first Escape only cancels the draft");
            assert_eq!(
                cx.read(|cx| cx.global::<Studio>().settings_window),
                Some(handle)
            );
            settings.update(|window, cx| window.draw(cx).clear(cx));
            settings.simulate_keystrokes("escape");
            cx.run_until_parked();
        }
        assert_eq!(cx.windows(), vec![test.main.into()]);
        assert!(cx.read(|cx| cx.global::<Studio>().settings_window.is_none()));
        assert_eq!(
            fs::read_to_string(test.tree.0.join("settings/settings.json")).unwrap(),
            "{}"
        );
        cx.read(|cx| {
            assert!(matches!(
                cx.global::<Studio>()
                    .settings
                    .read(cx)
                    .snapshot()
                    .item(SettingKey::Hilbench),
                hbs_project::settings::ItemState::Empty
            ));
        });
        assert_eq!(test.quit.get(), 0);
    }
}

struct SettingsImeHost {
    input: Entity<TextInput>,
}
impl Render for SettingsImeHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .key_context("HbsSettings")
            .child(self.input.clone())
    }
}

#[gpui::test]
async fn settings_registered_keys_are_suppressed_by_composition_after_product_startup(
    cx: &mut TestAppContext,
) {
    let _test = Test::new(cx, Some("{}"), false).await;
    // SettingsPanel deliberately keeps its inputs private. A kit input under
    // its documented context exercises the product's complete registration
    // order; the actual settings handlers are exercised by the tests above.
    let (host, visual) = cx.add_window_view(|window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let input = cx.new(|cx| TextInput::new(appearance, InputTextStyle::Ui, 0, window, cx));
        window.activate_window();
        window.focus(&input.read(cx).focus_handle(cx), cx);
        SettingsImeHost { input }
    });
    visual.run_until_parked();
    visual.update(|window, cx| window.draw(cx).clear(cx));
    let input = host.read_with(visual, |host, _| host.input.clone());
    let keys = [
        ("escape", "DismissSettings"),
        ("ctrl-w", "CloseSettings"),
        ("ctrl-f", "SearchSettings"),
    ];
    for (key, action) in keys {
        visual.update(|_, cx| {
            let key = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            let keymap = cx.key_bindings();
            // TextInput reserves ordinary Escape for its own cancellation.
            // Check the window actions in their own scope, then check their
            // suppression below using the real focused composition context.
            let context = gpui::KeyContext::parse("HbsSettings").unwrap();
            let (bindings, pending) = keymap.borrow().bindings_for_input(&[key], &[context]);
            assert!(!pending);
            assert!(
                bindings
                    .iter()
                    .any(|binding| binding.action().name().ends_with(action))
            );
        });
    }
    visual.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx);
        });
        window.draw(cx).clear(cx);
    });
    for (key, _) in keys {
        visual.update(|window, cx| {
            let key = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            let keymap = cx.key_bindings();
            let (bindings, pending) = keymap
                .borrow()
                .bindings_for_input(&[key], &window.context_stack());
            assert!(
                bindings.is_empty(),
                "settings action must be masked during composition"
            );
            assert!(!pending);
        });
        visual.simulate_keystrokes(key);
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            assert_eq!(input.read(cx).composition(), Some("한"));
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
            assert!(!window.has_pending_keystrokes());
        });
    }
}
