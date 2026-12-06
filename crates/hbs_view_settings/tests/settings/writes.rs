//! Writing through the controls (49.5 "보내기", "거부"; `ux.md` 11 "바로 반영과 저장"): the
//! write cases of contract 27 against a real `Settings` over scratch folders, `저장 중`, a
//! write that fails and its second cause, the values the view or the workspace does not take,
//! the ends of `-` and `+`, the window's appearance left alone, and the theme the frame records.

use super::*;
use gpui::TestAppContext;
use hbs_ui::theme::{Theme, ThemeMode};
use hbs_view_settings::{FieldFrame, ItemLineKind, SettingsCategory};
use hbs_workspace::fixtures::{SetChange, set_cases};
use hbs_workspace::{SettingKey, SettingValue, ThemeModeSetting};

use crate::support::SettingsHarness;

/// How a test drives a control.
#[derive(Clone, Copy, Debug)]
enum Drive {
    /// The word from the theme mode's list: `Down` opens it, `Down` moves, `Enter` chooses.
    Choose(usize),
    /// A text and `Enter`.
    Enter(&'static str),
    /// A text, then focus leaves the field (`Tab`).
    Leave(&'static str),
    StepUp,
    /// `기본값으로`.
    Reset,
    /// The field emptied and `Enter`.
    EmptyEnter,
    /// `기본값으로` is off: nothing to reset.
    ResetOff,
    /// The toggle of setting 11, pressed with `Space` (package AIC-S).
    Toggle,
}

/// The way each write case of `set_cases()` is driven: every way of 49.5 is used.
fn drive_of(name: &str) -> Drive {
    match name {
        "set_an_integer" => Drive::Enter("18"),
        "set_keeps_comments_and_unknown_keys" => Drive::Choose(0),
        "set_a_path_as_a_basic_string" => Drive::Enter(r"C:\hbs-fixture\에이전트 폴더\claude.exe"),
        "set_only_the_value_token" => Drive::Leave("22"),
        // The file's `0x10` is shown as `16`: the text `016` differs from it and is sixteen.
        "set_writes_an_integer_in_decimal" => Drive::Enter("016"),
        "set_a_value_of_the_wrong_type" => Drive::Enter("system"),
        "set_beside_an_invalid_value" => Drive::StepUp,
        "set_with_bom_and_crlf" => Drive::Leave("20"),
        "set_without_a_final_line_break" => Drive::Enter("12"),
        "insert_after_the_last_line" => Drive::Enter("14"),
        "insert_after_a_comment_on_the_last_line" => Drive::StepUp,
        "insert_with_crlf" => Drive::Enter("15"),
        "insert_takes_the_line_break_of_the_last_line" => Drive::Leave("13"),
        "insert_a_path_with_hangul_and_a_space" => {
            Drive::Leave(r"C:\hbs-fixture\도구 폴더\copilot.exe")
        }
        "insert_into_an_empty_file" => Drive::Enter("14"),
        "insert_after_a_last_line_without_a_line_break" => Drive::Enter("14"),
        "insert_after_a_last_line_without_a_line_break_with_crlf" => Drive::Enter("15"),
        "reset_a_middle_line" => Drive::EmptyEnter,
        "reset_a_line_with_its_comment_and_crlf" => Drive::Reset,
        "reset_without_a_final_line_break" => Drive::Reset,
        "reset_an_invalid_value" => Drive::Reset,
        "reset_a_key_the_file_does_not_hold" => Drive::ResetOff,
        "set_the_flag_keeps_comments_and_unknown_keys" => Drive::Toggle,
        "set_the_flag_off" => Drive::Toggle,
        // The text `"true"` is invalid, so the toggle is off and a press turns it on.
        "set_the_flag_over_a_text" => Drive::Toggle,
        "insert_the_flag_after_the_last_line" => Drive::Toggle,
        "reset_the_flag" => Drive::Reset,
        other => panic!("no way to drive the write case {other}"),
    }
}

/// Checks that a drive asks what the case's change is, so a wrong row of `drive_of` fails here
/// and not as a byte difference. `shown` is the font size in use, `on` whether the toggle is on.
fn assert_drive_fits(
    name: &str,
    key: SettingKey,
    drive: Drive,
    change: &SetChange,
    shown: u32,
    on: bool,
) {
    let words = ["system", "light", "dark"];
    let fits = match (drive, change) {
        (Drive::Choose(index), SetChange::Set(SettingValue::Mode(mode))) => {
            [
                ThemeModeSetting::Dark,
                ThemeModeSetting::Light,
                ThemeModeSetting::System,
            ][index]
                == *mode
        }
        (Drive::Enter(text) | Drive::Leave(text), SetChange::Set(value)) => match value {
            SettingValue::Mode(mode) => {
                words.iter().position(|word| *word == text).map(|index| {
                    [
                        ThemeModeSetting::System,
                        ThemeModeSetting::Light,
                        ThemeModeSetting::Dark,
                    ][index]
                }) == Some(*mode)
            }
            SettingValue::Language(language) => text == language.code(),
            SettingValue::Px(px) => text.parse::<u32>().ok() == Some(*px),
            SettingValue::Path(path) => text == &**path,
            // Setting 11 has no text field.
            SettingValue::Flag(_) | SettingValue::Depth(_) => false,
        },
        (Drive::Toggle, SetChange::Set(SettingValue::Flag(flag))) => {
            key == SettingKey::AgentOperationsWithoutApproval && *flag != on
        }
        (Drive::StepUp, SetChange::Set(SettingValue::Px(px))) => *px == shown + 1,
        (Drive::Reset | Drive::EmptyEnter | Drive::ResetOff, SetChange::Reset) => true,
        _ => false,
    };
    assert!(fits, "{name}: {drive:?} does not ask {change:?} of {key:?}");
}

/// The size `-` and `+` start from: the set value, or the default (16, 15).
fn size_in_use(h: &mut SettingsHarness, key: SettingKey) -> u32 {
    match h.snapshot().values[key.index()].clone() {
        hbs_workspace::SettingState::Set(SettingValue::Px(px)) => px,
        _ if key == SettingKey::UiFontSize => 14,
        _ => 15,
    }
}

/// Catches a control that writes nothing, writes another value or another key, a text field
/// that writes on another event than `Enter` or leaving it, an empty field that is not a reset,
/// `-` and `+` that do not start from the size in use, and `기본값으로` that is on with
/// nothing to reset: after each case of `set_cases()` the file's bytes are its "after" bytes.
#[gpui::test]
fn every_write_case_through_its_control_gives_the_bytes_of_the_case(cx: &mut TestAppContext) {
    let _widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let cases = set_cases();
    assert_eq!(cases.len(), 27, "a new write case needs a row in drive_of");
    for case in &cases {
        h.scratch().write_settings(case.before);
        h.update_settings(|settings, cx| settings.reload(cx));
        h.draw();
        let drive = drive_of(case.name);
        let shown = size_in_use(&mut h, case.key);
        let on = h.snapshot().agent_operations_without_approval();
        assert_drive_fits(case.name, case.key, drive, &case.change, shown, on);
        match drive {
            Drive::Choose(index) => {
                choose_segment(&mut h, case.key, index);
            }
            Drive::Enter(text) => enter(&mut h, case.key, text),
            Drive::Leave(text) => {
                focus_part(&mut h, case.key, Part::Control);
                put(&mut h, text);
                h.key("tab");
            }
            Drive::StepUp => press(&mut h, case.key, Part::StepUp),
            Drive::Reset => press(&mut h, case.key, Part::Reset),
            Drive::EmptyEnter => enter(&mut h, case.key, ""),
            Drive::ResetOff => {
                focus_part(&mut h, case.key, Part::Reset);
                let reset = item(&mut h, case.key).buttons.last().cloned().unwrap();
                assert_eq!(reset.disabled.as_deref(), Some(OFF_EMPTY), "{}", case.name);
                h.key("enter");
            }
            Drive::Toggle => {
                focus_part(&mut h, case.key, Part::Control);
                h.key("space");
            }
        }
        h.draw();
        assert_eq!(
            h.scratch().settings_bytes().as_deref(),
            Some(case.after),
            "{}: {:?}",
            case.name,
            String::from_utf8_lossy(&h.scratch().settings_bytes().unwrap_or_default())
        );
        let written = item(&mut h, case.key);
        assert!(
            !written.lines.iter().any(|line| matches!(
                line.kind,
                ItemLineKind::Writing | ItemLineKind::NotStored | ItemLineKind::Refused
            )),
            "{}: {:?}",
            case.name,
            written.lines
        );
    }
    h.finish();
}

#[gpui::test]
fn a_stored_default_disables_reset_while_a_corrupt_value_stays_repairable(cx: &mut TestAppContext) {
    let original = b"language = 'en' # keep\ntheme_mode = 'dark'\nbutton_depth = 'soft_shadow'\nui_font_size = 14\ncontent_font_size = 0\n";
    let mut h = SettingsHarness::new(cx, Some(original));
    h.draw();
    for key in [
        SettingKey::Language,
        SettingKey::ThemeMode,
        SettingKey::ButtonDepth,
        SettingKey::UiFontSize,
    ] {
        let row = item(&mut h, key);
        let reset = row
            .buttons
            .iter()
            .find(|b| b.button == hbs_view_settings::ItemButton::Reset)
            .unwrap();
        assert_eq!(reset.disabled.as_deref(), Some("쓸 수 없음(이미 기본값임)"));
        focus_part(&mut h, key, Part::Reset);
        h.key("enter");
        h.draw();
    }
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(&original[..]));
    let corrupt = item(&mut h, SettingKey::ContentFontSize);
    assert!(
        corrupt
            .lines
            .iter()
            .any(|line| line.kind == ItemLineKind::Invalid)
    );
    assert!(corrupt.buttons.last().unwrap().disabled.is_none());
    focus_part(&mut h, SettingKey::ContentFontSize, Part::Reset);
    h.key("enter");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&original[..original.len() - b"content_font_size = 0\n".len()])
    );
    h.finish();
}

#[gpui::test]
fn settings_header_navigation_language_and_footer_fit_the_confirmed_window(
    cx: &mut TestAppContext,
) {
    let mut h = SettingsHarness::new(cx, None);
    h.cx.simulate_resize(gpui::size(gpui::px(820.), gpui::px(520.)));
    h.update(|view, _, cx| view.set_bench_status(Some("연결 안 됨".into()), cx));
    h.draw();
    let header = h.cx.debug_bounds("dialog-header").unwrap();
    let footer = h.cx.debug_bounds("dialog-footer").unwrap();
    let row = h.cx.debug_bounds("settings-category-0").unwrap();
    let name = h.cx.debug_bounds("settings-category-label-0").unwrap();
    let language = h.cx.debug_bounds("settings-language-field").unwrap();
    let chevron = h.cx.debug_bounds("combo-chevron").unwrap();
    assert_eq!(language.size.width, gpui::px(170.));
    assert!(chevron.left() > language.center().x && chevron.right() <= language.right());
    assert!(h.cx.debug_bounds("text:English").is_some());
    assert!(h.cx.debug_bounds("text:설정 — hbstudio").is_some());
    assert!(
        h.cx.debug_bounds("text:기본값: One Dark · 은은한 그림자 · UI 14")
            .is_some()
    );
    assert!(h.cx.debug_bounds("bench-status-연결 안 됨").is_some());
    assert!(header.bottom() <= row.top() && row.bottom() < footer.top());
    assert!(name.left() - row.left() < gpui::px(15.));
    assert!(footer.bottom() <= gpui::px(520.) && language.left() > row.right());
    h.finish();
}

#[gpui::test]
fn the_depth_choices_and_reset_share_one_row_at_default_and_plus_four(cx: &mut TestAppContext) {
    use gpui::{px, size};
    use hbs_ui::UiLanguage;

    let mut h = SettingsHarness::new(cx, None);
    h.cx.simulate_resize(size(px(820.), px(520.)));
    for language in [UiLanguage::English, UiLanguage::Korean] {
        let appearance = h.appearance.clone();
        h.cx.update(|_, cx| {
            appearance.update(cx, |look, cx| look.set_language(language, cx));
        });
        for (ui, content) in [(14, 15), (18, 19)] {
            h.fonts(ui, content);
            let panel = h.cx.debug_bounds("settings-items").unwrap();
            let info = h.cx.debug_bounds("settings-info-2").unwrap();
            let actions = h.cx.debug_bounds("settings-actions-2").unwrap();
            let reset = h.cx.debug_bounds("settings-reset-2-label").unwrap();
            assert!(
                info.right() <= actions.left()
                    && info.top() < actions.center().y
                    && actions.center().y < info.bottom(),
                "{language:?} {ui}: {info:?}, {actions:?}"
            );
            let mut right = actions.left();
            for choice in [
                "settings-choice-8-label",
                "settings-choice-9-label",
                "settings-choice-10-label",
                "settings-choice-11-label",
                "settings-reset-2-label",
            ] {
                let label = h.cx.debug_bounds(choice).unwrap();
                assert!(
                    label.left() >= right
                        && label.right() <= panel.right()
                        && label.size.width > px(0.),
                    "{language:?} {ui}: {choice} {label:?}"
                );
                assert!(
                    (label.center().y - reset.center().y).abs() <= px(1.),
                    "{language:?} {ui}: {choice} {label:?}, {reset:?}"
                );
                right = label.right();
            }
        }
    }
    h.finish();
}

#[gpui::test]
fn wheel_and_scrollbar_reveal_the_last_setting_above_the_fixed_footer(cx: &mut TestAppContext) {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, TouchPhase, point, px, size};

    // Each unsupported stored value adds its genuine explanation to the Appearance page.
    let mut h = SettingsHarness::new(
        cx,
        Some(b"language = 'unknown'\ntheme_mode = 'unknown'\nbutton_depth = 'unknown'\n"),
    );
    h.cx.simulate_resize(size(px(820.), px(520.)));
    h.fonts(18, 19);
    let viewport = h.cx.debug_bounds("settings-items").unwrap();
    let footer = h.cx.debug_bounds("dialog-footer").unwrap();
    assert!(viewport.bottom() <= footer.top());
    let wheel = |h: &mut SettingsHarness, y| {
        h.cx.simulate_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(y))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: gpui::ScrollSource::default(),
        });
        h.draw();
    };
    let last_is_visible = |h: &mut SettingsHarness| {
        h.cx.debug_bounds("settings-actions-4")
            .is_some_and(|last| last.top() >= viewport.top() && last.bottom() <= footer.top())
    };
    assert!(!last_is_visible(&mut h));
    wheel(&mut h, -2000.);
    assert!(last_is_visible(&mut h));
    wheel(&mut h, 2000.);
    assert!(!last_is_visible(&mut h));
    let end_of_track = point(viewport.right() - px(2.), viewport.bottom() - px(2.));
    h.cx.simulate_click(end_of_track, Modifiers::none());
    h.draw();
    assert!(last_is_visible(&mut h));
    assert_eq!(h.cx.debug_bounds("dialog-footer"), Some(footer));
    h.finish();
}

/// Catches a write that is not shown while it runs, and `저장 중` that stays after it.
#[gpui::test]
fn a_write_shows_writing_until_it_ends(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\n"));
    h.draw();
    focus_part(&mut h, SettingKey::UiFontSize, Part::Control);
    put(&mut h, "18");
    // `Enter` without letting the write run.
    key_now(&mut h, "enter");
    assert_eq!(
        item(&mut h, SettingKey::UiFontSize),
        size_item(
            SettingKey::UiFontSize,
            text("18"),
            None,
            [None; 3],
            vec![line(ItemLineKind::Writing, "저장 중")]
        )
    );
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 16\n"[..])
    );
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).lines, []);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 18\n"[..])
    );
    h.finish();
}

/// Catches a failed write that is not shown, a message without the failed step and the
/// system's text (the second cause, ER-4), a file changed by a failed write, and a refusal that
/// stays after the same key was written.
#[gpui::test]
fn a_failed_write_names_its_step_and_a_later_write_of_the_key_clears_it(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\n"));
    h.draw();
    let locked = lock_file(&h.scratch().settings_file());
    enter(&mut h, SettingKey::UiFontSize, "18");
    h.draw();
    let hbs_workspace::Stored::No(hbs_workspace::WriteRefusal::Io(failure)) =
        h.snapshot().stored[SettingKey::UiFontSize.index()].clone()
    else {
        panic!("not refused: {:?}", h.snapshot().stored);
    };
    assert!(!failure.message.is_empty());
    assert_eq!(
        item(&mut h, SettingKey::UiFontSize).lines,
        [line(
            ItemLineKind::NotStored,
            &format!(
                "저장하지 못함: 파일을 견주지 못함: 운영체제 원문: {}",
                failure.message.trim()
            )
        )]
    );
    // The value the user chose is shown; it is not in the file.
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("18"));
    drop(locked);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 16\n"[..])
    );
    enter(&mut h, SettingKey::UiFontSize, "19");
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).lines, []);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 19\n"[..])
    );
    // A file another handle holds open for reading only: the compare reads it, the replace
    // fails.
    let held = hold_open(&h.scratch().settings_file());
    enter(&mut h, SettingKey::UiFontSize, "20");
    h.draw();
    let hbs_workspace::Stored::No(hbs_workspace::WriteRefusal::Io(failure)) =
        h.snapshot().stored[SettingKey::UiFontSize.index()].clone()
    else {
        panic!("not refused: {:?}", h.snapshot().stored);
    };
    assert_eq!(
        item(&mut h, SettingKey::UiFontSize).lines,
        [line(
            ItemLineKind::NotStored,
            &format!(
                "저장하지 못함: 파일을 바꾸지 못함: 운영체제 원문: {}",
                failure.message.trim()
            )
        )]
    );
    drop(held);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 19\n"[..])
    );
    h.finish();
}

/// Holds the file at `path` open for reading, shared for reading only: it can be read and
/// not replaced.
fn hold_open(path: &std::path::Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    // `FILE_SHARE_READ` of Win32.
    const SHARE_READ: u32 = 1;
    match std::fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(path)
    {
        Ok(file) => file,
        Err(error) => panic!("opening {} failed: {error}", path.display()),
    }
}

/// Catches a field that loses what the user is typing when a new snapshot comes while it has
/// focus, and a field that keeps following its own text after it was sent.
#[gpui::test]
fn a_field_with_focus_keeps_the_users_text_against_a_new_snapshot(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\ncontent_font_size = 14\n"));
    h.draw();
    focus_part(&mut h, SettingKey::UiFontSize, Part::Control);
    put(&mut h, "2");
    // Another writer changes both sizes and the file is read again.
    h.scratch()
        .write_settings(b"ui_font_size = 17\ncontent_font_size = 20\n");
    h.update_settings(|settings, cx| settings.reload(cx));
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("2"));
    assert_eq!(item(&mut h, SettingKey::ContentFontSize).field, text("20"));
    put(&mut h, "21");
    h.key("enter");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 21\ncontent_font_size = 20\n"[..])
    );
    // Sent: the field follows the file again, focus or not.
    h.scratch()
        .write_settings(b"ui_font_size = 23\ncontent_font_size = 20\n");
    h.update_settings(|settings, cx| settings.reload(cx));
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("23"));
    h.finish();
}

/// Catches a refused value that is written, cleared from the field, or shown without its
/// reason, and a refusal that outlives a new text, `기본값으로`, or a new value of the key.
#[gpui::test]
fn a_refused_value_stays_in_the_field_with_its_reason_and_nothing_is_written(
    cx: &mut TestAppContext,
) {
    let before = concat!(
        "theme_mode = \"dark\"\n",
        "ui_font_size = 16\n",
        "content_font_size = 14\n",
        "claude_path = 'C:\\hbs-fixture\\claude.exe'\n",
    )
    .as_bytes();
    let mut h = SettingsHarness::new(cx, Some(before));
    h.draw();
    let refused = |field: &str, reason: &str| {
        (
            text(field),
            vec![line(
                ItemLineKind::Refused,
                &format!("받지 않는 값: {reason}"),
            )],
        )
    };
    let cases = [
        // The workspace refuses a size out of range.
        (SettingKey::UiFontSize, "40", "12~24 밖"),
        // The view refuses what is no number, and a number beyond `u32`.
        (SettingKey::UiFontSize, "열여덟", "값의 종류가 맞지 않음"),
        (SettingKey::UiFontSize, " 18", "값의 종류가 맞지 않음"),
        (SettingKey::ContentFontSize, "99999999999", "12~24 밖"),
        // The workspace refuses a relative path; a path is not trimmed.
        (
            SettingKey::ClaudePath,
            r"agents\claude.exe",
            "절대 경로가 아님",
        ),
    ];
    for (key, typed, reason) in cases {
        enter(&mut h, key, typed);
        h.draw();
        let drawn = item(&mut h, key);
        let (field, lines) = refused(typed, reason);
        assert_eq!(drawn.field, field, "{typed}");
        assert_eq!(
            drawn
                .lines
                .iter()
                .filter(|line| line.kind == ItemLineKind::Refused)
                .cloned()
                .collect::<Vec<_>>(),
            lines,
            "{typed}"
        );
        assert_eq!(
            h.scratch().settings_bytes().as_deref(),
            Some(before),
            "{typed}"
        );
    }
    let has_refusal = |item: &ItemFrame| {
        item.lines
            .iter()
            .any(|line| line.kind == ItemLineKind::Refused)
    };
    // A new text ends the refusal before anything is sent.
    enter(&mut h, SettingKey::UiFontSize, "40");
    h.draw();
    assert!(has_refusal(&item(&mut h, SettingKey::UiFontSize)));
    put(&mut h, "4");
    assert!(!has_refusal(&item(&mut h, SettingKey::UiFontSize)));
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("4"));
    // New snapshots that do not change the key keep it: another key is written meanwhile.
    enter(&mut h, SettingKey::UiFontSize, "40");
    press(&mut h, SettingKey::ContentFontSize, Part::StepDown);
    h.draw();
    assert!(h.scratch().settings_bytes().is_some_and(|bytes| {
        bytes.ends_with(b"content_font_size = 13\nclaude_path = 'C:\\hbs-fixture\\claude.exe'\n")
    }));
    let kept = item(&mut h, SettingKey::UiFontSize);
    assert!(has_refusal(&kept));
    assert_eq!(kept.field, text("40"));
    // `기본값으로` ends it and resets the key.
    press(&mut h, SettingKey::UiFontSize, Part::Reset);
    h.draw();
    let reset = item(&mut h, SettingKey::UiFontSize);
    assert!(!has_refusal(&reset));
    assert_eq!(reset.field, empty(Some("14")));
    // A new value of the key in the file ends it: the field follows the file.
    enter(&mut h, SettingKey::ContentFontSize, "99");
    h.draw();
    assert!(has_refusal(&item(&mut h, SettingKey::ContentFontSize)));
    let search = h.view_focus();
    h.focus(&search);
    let now = h.scratch().settings_bytes().unwrap();
    let changed = String::from_utf8(now)
        .unwrap()
        .replace("content_font_size = 13", "content_font_size = 20");
    h.scratch().write_settings(changed.as_bytes());
    h.update_settings(|settings, cx| settings.reload(cx));
    h.draw();
    let followed = item(&mut h, SettingKey::ContentFontSize);
    assert!(!has_refusal(&followed));
    assert_eq!(followed.field, text("20"));
    h.finish();
}

/// Tab visits the four controls in their painted left-to-right order.
#[gpui::test]
fn font_size_tab_order_decrements_edits_increments_and_resets(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\n"));
    h.draw();
    let key = SettingKey::UiFontSize;
    focus_part(&mut h, key, Part::StepDown);
    h.key("enter");
    h.draw();
    assert_eq!(item(&mut h, key).field, text("15"));
    h.key("tab");
    put(&mut h, "19");
    h.key("enter");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 19\n"[..])
    );
    h.key("tab");
    h.key("enter");
    h.draw();
    assert_eq!(item(&mut h, key).field, text("20"));
    h.key("tab");
    h.key("enter");
    h.draw();
    assert!(h.scratch().settings_bytes().unwrap_or_default().is_empty());
    h.finish();
}

/// Catches `-` and `+` that are on at the ends of the range, or that write past them.
#[gpui::test]
fn minus_and_plus_are_off_at_the_ends_of_the_range(cx: &mut TestAppContext) {
    let before = b"ui_font_size = 12\ncontent_font_size = 24\n";
    let mut h = SettingsHarness::new(cx, Some(before));
    h.draw();
    choose(&mut h, SettingsCategory::Appearance);
    assert_eq!(
        item(&mut h, SettingKey::UiFontSize).buttons[..2],
        size_item(
            SettingKey::UiFontSize,
            FieldFrame::Hidden,
            None,
            [Some("쓸 수 없음(가장 작은 크기)"), None, None],
            vec![]
        )
        .buttons[..2]
    );
    assert_eq!(
        item(&mut h, SettingKey::ContentFontSize).buttons[..2],
        size_item(
            SettingKey::ContentFontSize,
            FieldFrame::Hidden,
            None,
            [None, Some("쓸 수 없음(가장 큰 크기)"), None],
            vec![]
        )
        .buttons[..2]
    );
    press(&mut h, SettingKey::UiFontSize, Part::StepDown);
    press(&mut h, SettingKey::ContentFontSize, Part::StepUp);
    h.draw();
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(&before[..]));
    // Away from the ends they write.
    press(&mut h, SettingKey::UiFontSize, Part::StepUp);
    press(&mut h, SettingKey::ContentFontSize, Part::StepDown);
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 13\ncontent_font_size = 23\n"[..])
    );
    h.finish();
}

/// Catches a view that applies a theme mode or a font size to its window itself (49.5: the
/// assembly applies appearance to every window).
#[gpui::test]
fn the_window_appearance_is_not_changed_by_the_view(cx: &mut TestAppContext) {
    let _widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, Some(b"theme_mode = \"light\"\n"));
    h.draw();
    let before = h.style();
    focus_part(&mut h, SettingKey::ThemeMode, Part::Control);
    // The first segment is One Dark.
    h.key("enter");
    enter(&mut h, SettingKey::UiFontSize, "24");
    enter(&mut h, SettingKey::ContentFontSize, "12");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"theme_mode = \"dark\"\nui_font_size = 24\ncontent_font_size = 12\n"[..])
    );
    let after = h.style();
    assert!(after.theme == before.theme);
    assert_eq!(
        (
            after.metrics.rem_pixels(1.),
            after.metrics.content_font_size()
        ),
        (
            before.metrics.rem_pixels(1.),
            before.metrics.content_font_size()
        )
    );
    h.finish();
}

/// Catches a frame that does not record the theme its render drew with, or records another
/// one (49.17, package S2-RF-G: the assembly's test of the theme mode reads it): after a render
/// it is the appearance's theme, and each mode set on the window's appearance is the theme of
/// the next render.
#[gpui::test]
fn the_frame_records_the_theme_the_render_drew_with(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let drawn = h.style().theme;
    assert_eq!(h.frame().theme, Some(drawn));
    let appearance = h.appearance.clone();
    for (mode, theme) in [
        (ThemeMode::Dark, Theme::Dark),
        (ThemeMode::Light, Theme::Light),
        (ThemeMode::Dark, Theme::Dark),
    ] {
        h.cx.update(|_, cx| appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx)));
        h.draw();
        assert_eq!(h.frame().theme, Some(theme), "{mode:?}");
    }
    h.finish();
}

/// Catches a key the range patch cannot rewrite shown without its cause, or as a value this
/// version does not know (`hbs_files.md` 21: "여기서는 고칠 수 없음").
#[gpui::test]
fn a_key_written_as_a_table_is_not_stored_and_says_why(cx: &mut TestAppContext) {
    let _widgets = Widgets::watch(cx);
    let before = b"[theme_mode]\nname = \"dark\"\n";
    let mut h = SettingsHarness::new(cx, Some(before));
    h.draw();
    focus_part(&mut h, SettingKey::ThemeMode, Part::Control);
    // The third segment follows the system.
    h.key("tab");
    h.key("tab");
    h.key("enter");
    h.draw();
    assert_eq!(
        item(&mut h, SettingKey::ThemeMode)
            .lines
            .iter()
            .filter(|line| line.kind == ItemLineKind::NotStored)
            .cloned()
            .collect::<Vec<_>>(),
        [line(
            ItemLineKind::NotStored,
            "저장하지 못함: 여기서는 고칠 수 없음"
        )]
    );
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(&before[..]));
    h.finish();
}

#[gpui::test]
fn depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines(
    cx: &mut TestAppContext,
) {
    let before = b"# fixture\r\nbutton_depth = 'bad' # keep\r\nextra = 3\r\n";
    let mut h = SettingsHarness::new(cx, Some(before));
    h.draw();
    let key = SettingKey::ButtonDepth;
    let invalid = item(&mut h, key);
    assert_eq!(invalid.field, empty(Some("soft_shadow")));
    assert!(
        invalid
            .lines
            .iter()
            .any(|line| line.kind == ItemLineKind::Invalid
                && line.text.contains("'bad'")
                && line.text.contains("gradient"))
    );
    assert!(
        invalid
            .lines
            .iter()
            .any(|line| line.kind == ItemLineKind::DrawnWithDefault)
    );
    for (index, word) in ["flat", "bevel", "soft_shadow", "gradient"]
        .into_iter()
        .enumerate()
    {
        choose_segment(&mut h, key, index);
        h.draw();
        assert_eq!(item(&mut h, key).field, text(word));
        assert_eq!(h.snapshot().button_depth().word(), word);
        for (n, label) in [
            "text:평평",
            "text:베벨",
            "text:은은한 그림자",
            "text:그라데이션",
        ]
        .into_iter()
        .enumerate()
        {
            let bounds = h.cx.debug_bounds(label).unwrap();
            let highlighted = h.cx.update(|window, _| {
                let scale = window.scale_factor();
                let selected_color = gpui::Hsla::from(gpui::rgba(0x363c46ff));
                window.painted_quads().iter().any(|quad| {
                    let close = |actual: f32, expected: gpui::Pixels| {
                        (actual - f32::from(expected) * scale).abs() <= 1.
                    };
                    quad.background == selected_color.into()
                        && close(quad.bounds.left().as_f32(), bounds.left())
                        && close(quad.bounds.top().as_f32(), bounds.top())
                        && close(quad.bounds.right().as_f32(), bounds.right())
                        && close(quad.bounds.bottom().as_f32(), bounds.bottom())
                })
            });
            assert_eq!(highlighted, n == index, "{word}: {label}");
        }
        assert_eq!(
            h.scratch().settings_bytes().unwrap(),
            format!("# fixture\r\nbutton_depth = \"{word}\" # keep\r\nextra = 3\r\n").as_bytes()
        );
    }
    press(&mut h, key, Part::Reset);
    h.draw();
    assert_eq!(item(&mut h, key).field, empty(Some("soft_shadow")));
    assert_eq!(
        h.scratch().settings_bytes().unwrap(),
        b"# fixture\r\nextra = 3\r\n"
    );
    h.finish();
}

#[gpui::test]
fn language_picker_changes_only_its_root_key_and_default_keeps_invalid_raw_text(
    cx: &mut TestAppContext,
) {
    let initial = b"# Keep this comment.\r\nlanguage = 'xx' # old\r\nextra = 3\r\n";
    let mut h = SettingsHarness::new(cx, Some(initial));
    h.draw();
    assert_eq!(h.snapshot().language(), hbs_workspace::Language::English);
    let invalid = item(&mut h, SettingKey::Language);
    assert!(
        invalid
            .lines
            .iter()
            .any(|line| line.text.contains("'xx'") && line.text.contains("en, ko"))
    );
    assert_eq!(invalid.field, empty(Some("en")));
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(&initial[..]));
    enter(&mut h, SettingKey::Language, "ko");
    assert_eq!(h.snapshot().language(), hbs_workspace::Language::Korean);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"# Keep this comment.\r\nlanguage = \"ko\" # old\r\nextra = 3\r\n"[..])
    );
    press(&mut h, SettingKey::Language, Part::Reset);
    assert_eq!(h.snapshot().language(), hbs_workspace::Language::English);
    assert_eq!(item(&mut h, SettingKey::Language).field, empty(Some("en")));
    h.finish();
}
