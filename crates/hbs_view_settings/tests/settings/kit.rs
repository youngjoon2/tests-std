//! The kit's refusals and failed paints in the fields of the window (`hbs_view_settings.md`
//! 49.16; package S2-RF-G, the stage-wide review's honesty-3): each is a `SettingsViewEvent`
//! with the field's name and the kit's text, for the assembly's notice; a refusal the view's own
//! call handled (a value the one-line field cannot hold) is not.

use super::*;
use gpui::TestAppContext;
use hbs_ui::TextInputEvent;
use hbs_view_settings::{SettingsCategory, SettingsView, SettingsViewEvent};
use hbs_workspace::SettingKey;

use crate::support::{Recorder, SettingsHarness};

/// The settings file of these tests: one key, so that a write would show.
const FILE: &[u8] = b"ui_font_size = 16\n";

/// The notice of a refused edit: `[English, Korean]` (ADR 0037 A), the field's name and the
/// kit's text in each language.
fn rejected(english: &str, korean: &str) -> SettingsViewEvent {
    SettingsViewEvent::FieldRejected([english.to_owned().into(), korean.to_owned().into()])
}

/// The notice of a failed paint: the field's name in each language before the kit's one text.
fn render_failed(english: &str, korean: &str) -> SettingsViewEvent {
    SettingsViewEvent::RenderFailed([english.to_owned().into(), korean.to_owned().into()])
}

/// Records the events of the harness's view from now on.
fn record(h: &mut SettingsHarness) -> Recorder<SettingsViewEvent> {
    let view = h.view.clone();
    h.record::<SettingsView, SettingsViewEvent>(&view)
}

/// Catches a refusal of the kit that the view drops (the review's case: a path copied with its
/// line break), one without the field's name or the kit's text, and one that is sent or written.
#[gpui::test]
fn a_refused_paste_in_each_kind_of_field_is_a_notice_with_the_fields_name(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(FILE));
    h.draw();
    let events = record(&mut h);
    // The search field.
    let search = h.view_focus();
    h.focus(&search);
    put(&mut h, "글꼴\n");
    assert_eq!(
        events.take(),
        [rejected(
            "Search settings: Input requires a single line",
            "설정 찾기: 줄바꿈은 넣을 수 없음"
        )]
    );
    assert_eq!(h.frame().query.as_ref(), "");
    // A text field.
    focus_part(&mut h, SettingKey::ClaudePath, Part::Control);
    assert_eq!(events.take(), []);
    put(&mut h, "C:\\hbs-fixture\\claude.exe\n");
    assert_eq!(
        events.take(),
        [rejected(
            "Claude executable path: Input requires a single line",
            "Claude의 실행 파일 경로: 줄바꿈은 넣을 수 없음"
        )]
    );
    assert_eq!(item(&mut h, SettingKey::ClaudePath).field, empty(None));
    // `Enter` sends what the field holds: the refused text was never in it.
    h.key("enter");
    assert_eq!(events.take(), []);
    // The theme mode's combo box passes on its field's refusal.
    focus_part(&mut h, SettingKey::ThemeMode, Part::Control);
    assert_eq!(events.take(), []);
    put(&mut h, "dark\n");
    assert_eq!(
        events.take(),
        [rejected(
            "Theme mode: Input requires a single line",
            "테마 모드: 줄바꿈은 넣을 수 없음"
        )]
    );
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(FILE));
    h.finish();
}

/// Catches a failed paint that the view drops (the kit does not draw it in the field) and one
/// without the field's name or the kit's text, for the three kinds of field.
#[gpui::test]
fn a_failed_paint_of_each_kind_of_field_is_a_notice_with_the_fields_name(cx: &mut TestAppContext) {
    let widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, Some(FILE));
    h.draw();
    let events = record(&mut h);
    let fail = |h: &mut SettingsHarness, input: &gpui::Entity<hbs_ui::TextInput>| {
        h.cx.update(|_, cx| {
            input.update(cx, |_, cx| {
                cx.emit(TextInputEvent::RenderFailed("EXAMPLE 글꼴 오류".into()))
            })
        });
        h.draw();
    };
    let search = widgets.search(&mut h);
    fail(&mut h, &search);
    assert_eq!(
        events.take(),
        [render_failed(
            "Search settings: EXAMPLE 글꼴 오류",
            "설정 찾기: EXAMPLE 글꼴 오류"
        )]
    );
    focus_part(&mut h, SettingKey::CopilotPath, Part::Control);
    let field = widgets.focused(&mut h);
    assert_eq!(events.take(), []);
    fail(&mut h, &field);
    assert_eq!(
        events.take(),
        [render_failed(
            "Copilot executable path: EXAMPLE 글꼴 오류",
            "Copilot의 실행 파일 경로: EXAMPLE 글꼴 오류"
        )]
    );
    let combo = widgets.combo();
    let mode = h.read(|_, cx| combo.read(cx).input());
    fail(&mut h, &mode);
    assert_eq!(
        events.take(),
        [render_failed(
            "Theme mode: EXAMPLE 글꼴 오류",
            "테마 모드: EXAMPLE 글꼴 오류"
        )]
    );
    h.finish();
}

/// Catches the view's own refused placing of a value (a path with a line break, shown by its
/// control as `쓸 수 없음(줄바꿈은 넣을 수 없음)`, 49.15 item 6) sent on as a notice, at the first
/// snapshot or at a later one; and a user's refusal after it that is lost.
#[gpui::test]
fn a_value_the_view_cannot_place_is_said_by_its_control_and_is_no_notice(cx: &mut TestAppContext) {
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
    let events = record(&mut h);
    h.draw();
    choose(&mut h, SettingsCategory::Agents);
    assert_eq!(
        item(&mut h, SettingKey::ClaudePath).disabled.as_deref(),
        Some("쓸 수 없음(줄바꿈은 넣을 수 없음)")
    );
    assert_eq!(events.take(), []);
    // Another snapshot (a write of another key) places the value again.
    press(&mut h, SettingKey::UiFontSize, Part::StepUp);
    h.draw();
    assert_eq!(
        h.snapshot().values[SettingKey::UiFontSize.index()],
        hbs_workspace::SettingState::Set(hbs_workspace::SettingValue::Px(17))
    );
    assert_eq!(events.take(), []);
    // A refusal of the user in another field is still a notice.
    focus_part(&mut h, SettingKey::CopilotPath, Part::Control);
    put(&mut h, "a\nb");
    assert_eq!(
        events.take(),
        [rejected(
            "Copilot executable path: Input requires a single line",
            "Copilot의 실행 파일 경로: 줄바꿈은 넣을 수 없음"
        )]
    );
    h.finish();
}
