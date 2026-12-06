//! Settings-window font scenarios (contract 49.18).
use hbs_view_settings::SettingsFrame;

#[test]
fn an_unpainted_settings_frame_has_no_recorded_font_metrics() {
    assert_eq!(SettingsFrame::default().metrics, None);
}

#[gpui::test]
fn the_last_frame_records_the_two_sizes_used_to_draw_this_window(cx: &mut gpui::TestAppContext) {
    let mut h = crate::support::SettingsHarness::new(cx, None);
    h.fonts(19, 14);
    h.draw();
    let painted = h.frame().metrics.unwrap();
    assert_eq!(painted.ui_font().value(), 19);
    assert_eq!(painted.content_font().value(), 14);
    h.fonts(13, 21);
    h.draw();
    let painted = h.frame().metrics.unwrap();
    assert_eq!(painted.ui_font().value(), 13);
    assert_eq!(painted.content_font().value(), 21);
    h.finish();
}

#[gpui::test]
fn navigation_fields_and_section_insets_follow_the_ui_size(cx: &mut gpui::TestAppContext) {
    use gpui::{px, size};
    let mut h = crate::support::SettingsHarness::new(cx, None);
    h.cx.simulate_resize(size(px(1300.), px(900.)));
    for font in [12, 14, 18, 24] {
        h.fonts(font, 15);
        let nav = h.cx.debug_bounds("settings-navigation").unwrap();
        let search = h.cx.debug_bounds("settings-search-field").unwrap();
        let category = h.cx.debug_bounds("settings-category-0").unwrap();
        let items = h.cx.debug_bounds("settings-items").unwrap();
        let section = h.cx.debug_bounds("settings-section-Appearance").unwrap();
        let field = h.cx.debug_bounds("settings-language-field").unwrap();
        // The kit's steps (package UXR-VIS): the start line around the search and at the items'
        // side, the tight step under the search and the inset step above the items.
        for (actual, at_default) in [
            (nav.size.width, 220.),
            (search.left() - nav.left(), 12.),
            (search.top() - nav.top(), 12.),
            (category.top() - search.bottom(), 4.),
            (section.left() - items.left(), 12.),
            (section.top() - items.top(), 12.),
            (field.size.width, 170.),
        ] {
            assert!(
                (actual - px(at_default * font as f32 / 14.)).abs() <= px(1.),
                "UI {font}: {actual:?}, baseline {at_default}"
            );
        }
    }
    for (width, font) in [(820., 14), (928., 18), (820., 18), (700., 24)] {
        h.cx.simulate_resize(size(px(width), px(600.)));
        h.fonts(font, 15);
        let nav = h.cx.debug_bounds("settings-navigation").unwrap();
        let expected = (220. * font as f32 / 14.).min(width * 0.38);
        assert!(
            (nav.size.width - px(expected)).abs() <= px(1.),
            "window {width}, UI {font}: {nav:?}"
        );
    }
    h.finish();
}

#[gpui::test]
fn both_languages_paint_the_appearance_controls_and_describe_their_choices(
    cx: &mut gpui::TestAppContext,
) {
    let mut h = crate::support::SettingsHarness::new(cx, None);
    h.cx.simulate_resize(gpui::size(gpui::px(1050.), gpui::px(800.)));
    for (language, labels) in [
        (
            hbs_ui::UiLanguage::English,
            [
                "Language",
                "Language of the screen text. The command line follows --lang.",
                "Theme",
                "One Dark, One Light, or follow the system.",
                "Button depth",
                "How buttons and floating surfaces stand out.",
                "UI font size",
                "Integer px, 12 to 24. Spacing scales with this size.",
                "Content font size",
                "Integer px, 12 to 24.",
            ],
        ),
        (
            hbs_ui::UiLanguage::Korean,
            [
                "언어",
                "화면에 표시할 언어입니다. 명령줄 언어는 --lang으로 정합니다.",
                "테마",
                "One Dark, One Light 또는 시스템 테마를 고릅니다.",
                "단추 입체감",
                "단추와 떠 있는 면의 입체감을 정합니다.",
                "UI 글꼴 크기",
                "12~24 사이의 정수(px)입니다. 간격도 이 크기에 비례합니다.",
                "내용 글꼴 크기",
                "12~24 사이의 정수(px)입니다.",
            ],
        ),
    ] {
        let appearance = h.appearance.clone();
        h.cx.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(language, cx)));
        h.draw();
        for label in labels {
            let selector = Box::leak(hbs_ui::text_selector(label).into_boxed_str());
            assert!(h.cx.debug_bounds(selector).is_some(), "{label}");
        }
    }
    h.finish();
}
