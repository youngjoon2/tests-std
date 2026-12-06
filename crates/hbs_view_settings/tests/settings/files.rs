//! The frame of each settings snapshot (49.5, 49.6, 49.7; `ux.md` 11): every text of
//! `settings_cases()` after its read, a missing file, and the window before the first read.

use super::*;
use gpui::TestAppContext;
use hbs_view_settings::{
    BannerButton, BannerFrame, BannerKind, FieldFrame, ItemLineKind, SettingsCategory,
    SettingsView, SettingsViewEvent, UnknownListFrame,
};
use hbs_workspace::fixtures::{broken_cases, settings_cases};
use hbs_workspace::{SettingKey, SettingsFile};

use crate::support::SettingsHarness;

/// The items of `SETTINGS_ALL_KEYS` with the line each path has: `찾는 중` before the answer,
/// then `쓸 수 없음(파일 없음)` (the paths are invented). Setting 11 is on: its toggle is on and
/// the line `AI 조작 · 승인 없이 진행(설정 11)` is beside it.
fn all_keys(path_line: (ItemLineKind, &str)) -> Vec<ItemFrame> {
    let paths = [
        (SettingKey::ClaudePath, r"C:\hbs-fixture\agents\claude.exe"),
        (SettingKey::CodexNodePath, r"C:\hbs-fixture\agents\node.exe"),
        (
            SettingKey::CodexEntryPath,
            r"C:\hbs-fixture\agents\codex\bin\codex.js",
        ),
        (SettingKey::CodexCliPath, r"C:\hbs-fixture\agents\codex.exe"),
        (
            SettingKey::CopilotPath,
            r"C:\hbs-fixture\agents\copilot.exe",
        ),
    ];
    let mut items = vec![
        language_item(text("ko"), None, None, vec![]),
        mode_item(
            text("dark"),
            None,
            Some("쓸 수 없음(이미 기본값임)"),
            vec![],
        ),
        depth_item(text("bevel"), None, None, vec![]),
        size_item(SettingKey::UiFontSize, text("18"), None, [None; 3], vec![]),
        size_item(
            SettingKey::ContentFontSize,
            text("14"),
            None,
            [None; 3],
            vec![],
        ),
    ];
    for (key, path) in paths {
        items.push(path_item(
            key,
            text(path),
            None,
            None,
            vec![
                line(path_line.0, path_line.1),
                line(ItemLineKind::NextAgent, NEXT),
            ],
        ));
    }
    items.push(toggle_item(
        toggle(true),
        None,
        None,
        vec![line(ItemLineKind::WithoutApproval, WITHOUT_APPROVAL)],
    ));
    items
}

/// The agent items of a text that sets no path and not setting 11.
fn empty_paths() -> Vec<ItemFrame> {
    let mut items: Vec<ItemFrame> = PATH_KEYS
        .iter()
        .map(|key| {
            path_item(
                *key,
                empty(None),
                None,
                Some(OFF_EMPTY),
                vec![
                    line(ItemLineKind::PathUnavailable, "쓸 수 없음(비었음)"),
                    line(ItemLineKind::NextAgent, NEXT),
                ],
            )
        })
        .collect();
    items.push(toggle_unset());
    items
}

/// `SETTINGS_COMMENTS_UNKNOWN`: two set values, the rest unset.
fn comments_unknown() -> Vec<ItemFrame> {
    let mut items = vec![
        language_item(empty(Some("en")), None, Some(OFF_EMPTY), vec![]),
        mode_item(text("light"), None, None, vec![]),
        depth_item(empty(Some("soft_shadow")), None, Some(OFF_EMPTY), vec![]),
        size_item(SettingKey::UiFontSize, text("16"), None, [None; 3], vec![]),
        size_item(
            SettingKey::ContentFontSize,
            empty(Some("15")),
            None,
            [None, None, Some(OFF_EMPTY)],
            vec![],
        ),
    ];
    items.extend(empty_paths());
    items
}

/// `SETTINGS_INVALID_MODE`: the mode is drawn with its default and says so.
fn invalid_mode() -> Vec<ItemFrame> {
    let mut items = vec![
        language_item(empty(Some("en")), None, Some(OFF_EMPTY), vec![]),
        mode_item(
            empty(Some("dark")),
            None,
            None,
            vec![
                line(
                    ItemLineKind::Invalid,
                    "잘못된 값 \"sepia\": system, light, dark 가운데 하나가 아님",
                ),
                line(ItemLineKind::DrawnWithDefault, "기본값으로 그리는 중"),
            ],
        ),
        depth_item(empty(Some("soft_shadow")), None, Some(OFF_EMPTY), vec![]),
        size_item(SettingKey::UiFontSize, text("16"), None, [None; 3], vec![]),
        size_item(
            SettingKey::ContentFontSize,
            empty(Some("15")),
            None,
            [None, None, Some(OFF_EMPTY)],
            vec![],
        ),
    ];
    items.extend(empty_paths());
    items
}

/// `SETTINGS_FONT_OUT_OF_RANGE`: both sizes out of range, drawn with their defaults.
fn font_out_of_range() -> Vec<ItemFrame> {
    let mut items = vec![
        language_item(empty(Some("en")), None, Some(OFF_EMPTY), vec![]),
        mode_item(empty(Some("dark")), None, Some(OFF_EMPTY), vec![]),
        depth_item(empty(Some("soft_shadow")), None, Some(OFF_EMPTY), vec![]),
        size_item(
            SettingKey::UiFontSize,
            empty(Some("14")),
            None,
            [None; 3],
            vec![
                line(ItemLineKind::Invalid, "잘못된 값 40: 12~24 밖"),
                line(ItemLineKind::DrawnWithDefault, "기본값으로 그리는 중"),
            ],
        ),
        size_item(
            SettingKey::ContentFontSize,
            empty(Some("15")),
            None,
            [None; 3],
            vec![
                line(ItemLineKind::Invalid, "잘못된 값 11: 12~24 밖"),
                line(ItemLineKind::DrawnWithDefault, "기본값으로 그리는 중"),
            ],
        ),
    ];
    items.extend(empty_paths());
    items
}

/// `SETTINGS_WRONG_TYPES`: values of the wrong type and a relative path. An invalid path is
/// `쓸 수 없음(설정 오류)` and is not drawn with a default.
fn wrong_types() -> Vec<ItemFrame> {
    let wrong = |raw: &str| format!("잘못된 값 {raw}: 값의 종류가 맞지 않음");
    let drawn = || line(ItemLineKind::DrawnWithDefault, "기본값으로 그리는 중");
    let setting_error = || line(ItemLineKind::PathUnavailable, "쓸 수 없음(설정 오류)");
    let empty_path = |key| {
        path_item(
            key,
            empty(None),
            None,
            Some(OFF_EMPTY),
            vec![
                line(ItemLineKind::PathUnavailable, "쓸 수 없음(비었음)"),
                line(ItemLineKind::NextAgent, NEXT),
            ],
        )
    };
    vec![
        language_item(empty(Some("en")), None, Some(OFF_EMPTY), vec![]),
        mode_item(
            empty(Some("dark")),
            None,
            None,
            vec![line(ItemLineKind::Invalid, &wrong("1")), drawn()],
        ),
        depth_item(empty(Some("soft_shadow")), None, Some(OFF_EMPTY), vec![]),
        size_item(
            SettingKey::UiFontSize,
            empty(Some("14")),
            None,
            [None; 3],
            vec![line(ItemLineKind::Invalid, &wrong("\"16\"")), drawn()],
        ),
        size_item(
            SettingKey::ContentFontSize,
            empty(Some("15")),
            None,
            [None; 3],
            vec![line(ItemLineKind::Invalid, &wrong("15.5")), drawn()],
        ),
        path_item(
            SettingKey::ClaudePath,
            empty(None),
            None,
            None,
            vec![
                line(
                    ItemLineKind::Invalid,
                    r"잘못된 값 'agents\claude.exe': 절대 경로가 아님",
                ),
                setting_error(),
                line(ItemLineKind::NextAgent, NEXT),
            ],
        ),
        empty_path(SettingKey::CodexNodePath),
        empty_path(SettingKey::CodexEntryPath),
        empty_path(SettingKey::CodexCliPath),
        path_item(
            SettingKey::CopilotPath,
            empty(None),
            None,
            None,
            vec![
                line(ItemLineKind::Invalid, &wrong("true")),
                setting_error(),
                line(ItemLineKind::NextAgent, NEXT),
            ],
        ),
        toggle_unset(),
    ]
}

/// The banners and the unknown keys a case's frame holds besides its items.
fn assert_banners(name: &str, banners: &[BannerFrame], expected: &[BannerFrame]) {
    assert_eq!(banners, expected, "{name}");
}

/// Catches a value drawn for the wrong key, a default shown as the user's value, a missing
/// line or one in the wrong order, a button on or off for the wrong reason, a missing banner or
/// list of unknown keys, a broken file whose banner lacks the place, the excerpt or the
/// parser's message, and a button `설정 파일 열기` that does not ask for the file.
#[gpui::test]
fn each_fixture_text_is_drawn_after_its_read(cx: &mut TestAppContext) {
    let cases = settings_cases();
    let names: Vec<&str> = cases.iter().map(|case| case.name).collect();
    assert_eq!(
        names,
        [
            "all_keys",
            "comments_unknown",
            "invalid_mode",
            "font_out_of_range",
            "wrong_types",
            "duplicate_key",
            "syntax_error"
        ],
        "a new fixture text needs its expected frame here"
    );
    let mut h = SettingsHarness::new(cx, Some(cases[0].text));
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);

    // The first read ended; its paths were not answered yet.
    read_ended(&mut h);
    let expected = all_keys((ItemLineKind::PathChecking, "찾는 중"));
    let frame = h.frame();
    assert_eq!(frame.items, expected[..5], "all_keys before the answers");
    assert_eq!(frame.banners, []);
    assert_eq!(frame.unknown, None);
    choose_with(&mut h, SettingsCategory::Agents, key_now);
    assert_eq!(
        h.frame().items,
        expected[5..],
        "all_keys before the answers"
    );
    h.draw();
    assert_eq!(
        all_items(&mut h),
        all_keys((ItemLineKind::PathUnavailable, "쓸 수 없음(파일 없음)")),
        "all_keys after the answers"
    );

    let broken = broken_cases();
    for case in &cases[1..] {
        h.scratch().write_settings(case.text);
        h.update_settings(|settings, cx| settings.reload(cx));
        h.draw();
        assert_eq!(h.snapshot().values, case.expected.values, "{}", case.name);
        let items = all_items(&mut h);
        let frame = h.frame();
        match case.name {
            "comments_unknown" => {
                assert_eq!(items, comments_unknown(), "{}", case.name);
                assert_banners(case.name, &frame.banners, &[]);
                let Some(UnknownListFrame {
                    count,
                    constructed,
                    rows,
                }) = frame.unknown
                else {
                    panic!("no list of unknown keys");
                };
                assert_eq!(count, 1);
                assert!(!rows.is_empty());
                assert_eq!(constructed, rows.len());
                for row in rows {
                    assert_eq!(
                        (row.index, row.key.as_ref(), row.raw.as_ref()),
                        (0, "buffer_font_size", "14")
                    );
                }
            }
            "invalid_mode" => {
                assert_eq!(items, invalid_mode(), "{}", case.name);
                assert_banners(
                    case.name,
                    &frame.banners,
                    &[banner(BannerKind::InvalidValues, "잘못된 설정: 테마", None)],
                );
            }
            "font_out_of_range" => {
                assert_eq!(items, font_out_of_range(), "{}", case.name);
                assert_banners(
                    case.name,
                    &frame.banners,
                    &[banner(
                        BannerKind::InvalidValues,
                        "잘못된 설정: UI 글꼴 크기, 내용 글꼴 크기",
                        None,
                    )],
                );
            }
            "wrong_types" => {
                assert_eq!(items, wrong_types(), "{}", case.name);
                assert_banners(
                    case.name,
                    &frame.banners,
                    &[banner(
                        BannerKind::InvalidValues,
                        "잘못된 설정: 테마, UI 글꼴 크기, 내용 글꼴 크기, Claude의 실행 파일 경로, Copilot의 실행 파일 경로",
                        None,
                    )],
                );
            }
            "duplicate_key" | "syntax_error" => {
                assert!(matches!(h.snapshot().file, SettingsFile::Broken(_)));
                assert_eq!(items, unusable_items(), "{}", case.name);
                let place = broken
                    .iter()
                    .find(|broken| broken.name == case.name)
                    .unwrap();
                let [shown] = frame.banners.as_slice() else {
                    panic!("{}: {:?}", case.name, frame.banners);
                };
                assert!(
                    shown.detail.as_ref().is_some_and(|text| !text.is_empty()),
                    "{}: the parser's message",
                    case.name
                );
                assert_eq!(
                    shown,
                    &BannerFrame {
                        kind: BannerKind::FileNotUsable,
                        text: format!("설정 파일 오류: {}줄 {}칸", place.line, place.column).into(),
                        detail: shown.detail.clone(),
                        excerpt: Some(place.excerpt.into()),
                        button: Some(BannerButton::OpenFile),
                    },
                    "{}",
                    case.name
                );
                assert_eq!(frame.unknown, None);
                // `설정 파일 열기` asks the assembly to open the file.
                events.take();
                press_banner_button(&mut h);
                assert_eq!(events.take(), [SettingsViewEvent::OpenFileRequested]);
            }
            other => panic!("no expected frame for {other}"),
        }
    }
    h.finish();
}

/// Catches a missing file taken for one that cannot be used, a default shown as a set value,
/// `기본값으로` on with nothing to reset, and a banner for a file that is simply not there.
#[gpui::test]
fn a_missing_file_shows_every_setting_empty(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    assert_eq!(h.snapshot().file, SettingsFile::Missing);
    let mut expected = vec![
        language_item(empty(Some("en")), None, Some(OFF_EMPTY), vec![]),
        mode_item(empty(Some("dark")), None, Some(OFF_EMPTY), vec![]),
        depth_item(empty(Some("soft_shadow")), None, Some(OFF_EMPTY), vec![]),
        size_item(
            SettingKey::UiFontSize,
            empty(Some("14")),
            None,
            [None, None, Some(OFF_EMPTY)],
            vec![],
        ),
        size_item(
            SettingKey::ContentFontSize,
            empty(Some("15")),
            None,
            [None, None, Some(OFF_EMPTY)],
            vec![],
        ),
    ];
    expected.extend(empty_paths());
    assert_eq!(all_items(&mut h), expected);
    let frame = h.frame();
    assert_eq!(frame.banners, []);
    assert_eq!(frame.unknown, None);
    assert_eq!(frame.empty, None);
    h.finish();
}

/// Catches values shown before anything was read (a default taken for the user's), controls
/// that are on before the first read, and a missing `찾는 중`: the harness's first frame is
/// drawn before the read ends.
#[gpui::test]
fn before_the_first_read_nothing_is_shown_and_every_control_is_off(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"theme_mode = \"dark\"\nui_font_size = 18\n"));
    assert_eq!(h.snapshot().file, SettingsFile::NotRead);
    let frame = h.frame();
    assert_eq!(
        frame.banners,
        [banner(BannerKind::NotRead, "찾는 중", None)]
    );
    let off = Some(OFF_PENDING);
    assert_eq!(
        frame.items,
        [
            language_item(FieldFrame::Hidden, off, off, vec![]),
            mode_item(FieldFrame::Hidden, off, off, vec![]),
            depth_item(FieldFrame::Hidden, off, off, vec![]),
            size_item(
                SettingKey::UiFontSize,
                FieldFrame::Hidden,
                off,
                [off; 3],
                vec![]
            ),
            size_item(
                SettingKey::ContentFontSize,
                FieldFrame::Hidden,
                off,
                [off; 3],
                vec![]
            ),
        ]
    );
    assert_eq!(
        frame
            .categories
            .iter()
            .map(|category| (category.label.as_ref(), category.chosen))
            .collect::<Vec<_>>(),
        [("모양", true), ("에이전트", false), ("키보드", false)]
    );
    choose_with(&mut h, SettingsCategory::Agents, key_now);
    assert_eq!(h.snapshot().file, SettingsFile::NotRead);
    let mut expected: Vec<ItemFrame> = PATH_KEYS
        .iter()
        .map(|key| {
            path_item(
                *key,
                FieldFrame::Hidden,
                off,
                off,
                vec![
                    line(ItemLineKind::PathChecking, "찾는 중"),
                    line(ItemLineKind::NextAgent, NEXT),
                ],
            )
        })
        .collect();
    // The toggle shows no state and is off before the read: neither on nor off is known.
    expected.push(toggle_item(FieldFrame::Hidden, off, off, vec![]));
    assert_eq!(h.frame().items, expected);
    // Once read, the values are shown.
    h.draw();
    choose(&mut h, SettingsCategory::Appearance);
    assert_eq!(item(&mut h, SettingKey::ThemeMode).field, text("dark"));
    assert_eq!(h.frame().banners, []);
    h.finish();
}

/// Catches an excerpt of a long broken line shown without the mark of the side it was cut
/// on (`hbs_workspace.md` 27.21 item 6: a cut excerpt shows that it was cut).
#[gpui::test]
fn a_cut_excerpt_shows_where_it_was_cut(cx: &mut TestAppContext) {
    // A key written twice; its line is longer than an excerpt and the fault is at its start.
    let long = format!("ui_font_size = 18 # {}", "가".repeat(200));
    let text = format!("ui_font_size = 16\n{long}\n");
    let mut h = SettingsHarness::new(cx, Some(text.as_bytes()));
    h.draw();
    let banners = h.frame().banners;
    let [shown] = banners.as_slice() else {
        panic!("{banners:?}");
    };
    assert_eq!(shown.text.as_ref(), "설정 파일 오류: 2줄 1칸");
    let head: String = long.chars().take(160).collect();
    assert_eq!(shown.excerpt.as_deref(), Some(format!("{head}…").as_str()));
    // A string never closed at the end of a long line: the fault is at its end.
    let long = format!("theme_mode = \"{}", "a".repeat(300));
    h.scratch().write_settings(format!("{long}\n").as_bytes());
    h.update_settings(|settings, cx| settings.reload(cx));
    h.draw();
    let banners = h.frame().banners;
    let [shown] = banners.as_slice() else {
        panic!("{banners:?}");
    };
    assert_eq!(shown.text.as_ref(), "설정 파일 오류: 1줄 315칸");
    let tail: String = long.chars().skip(314 - 160).collect();
    assert_eq!(shown.excerpt.as_deref(), Some(format!("…{tail}").as_str()));
    h.finish();
}

/// Catches a value the kit's one-line field cannot hold (a path with a line break) shown as
/// something else, or a control that stays on with a field that does not hold its value.
#[gpui::test]
fn a_path_with_a_line_break_turns_its_control_off_and_can_be_reset(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(
        cx,
        Some(
            concat!(
                r#"claude_path = "C:\\hbs-fixture\na.exe""#,
                "\n",
                "ui_font_size = 16\n"
            )
            .as_bytes(),
        ),
    );
    h.draw();
    assert_eq!(
        h.snapshot().values[SettingKey::ClaudePath.index()],
        hbs_workspace::SettingState::Set(hbs_workspace::SettingValue::Path(
            "C:\\hbs-fixture\na.exe".into()
        ))
    );
    choose(&mut h, SettingsCategory::Agents);
    let drawn = item(&mut h, SettingKey::ClaudePath);
    assert_eq!(drawn.field, empty(None));
    assert_eq!(
        drawn.disabled.as_deref(),
        Some("쓸 수 없음(줄바꿈은 넣을 수 없음)")
    );
    assert_eq!(drawn.buttons.last().unwrap().disabled, None);
    press(&mut h, SettingKey::ClaudePath, Part::Reset);
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 16\n"[..])
    );
    let reset = item(&mut h, SettingKey::ClaudePath);
    assert_eq!(reset.field, empty(None));
    assert_eq!(reset.disabled, None);
    h.finish();
}

/// The reason of a control the kit's one-line field cannot hold (a path with a line break) is
/// said again in the new language after the window's language changes (review I9, ACC-7.25).
/// Catches the reason kept as the text of the language of the moment the value was placed (the
/// Korean reason still drawn in English).
#[gpui::test]
fn the_reason_of_an_unshowable_path_follows_the_window_language(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(
        cx,
        Some(concat!(r#"claude_path = "C:\\hbs-fixture\na.exe""#, "\n").as_bytes()),
    );
    h.draw();
    choose(&mut h, SettingsCategory::Agents);
    let reason = |lang| {
        let reason = hbs_ui::InputError::Multiline.unavailable_reason_in(lang);
        hbs_view_settings::unavailable_in(lang, &reason)
    };
    let korean = reason(hbs_ui::UiLanguage::Korean);
    assert_eq!(korean, "쓸 수 없음(줄바꿈은 넣을 수 없음)");
    let drawn = item(&mut h, SettingKey::ClaudePath);
    assert_eq!(drawn.disabled.as_deref(), Some(korean.as_str()));
    let appearance = h.appearance.clone();
    h.cx.update(|_, cx| {
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx))
    });
    h.draw();
    let english = reason(hbs_ui::UiLanguage::English);
    assert_ne!(english, korean);
    let drawn = item(&mut h, SettingKey::ClaudePath);
    assert_eq!(drawn.disabled.as_deref(), Some(english.as_str()));
    h.finish();
}
