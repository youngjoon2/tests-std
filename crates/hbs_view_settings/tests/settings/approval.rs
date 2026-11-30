//! Setting 11, "AI 조작을 승인 없이 진행" (`ux.md` 11; `hbs_view_settings.md` 「설정 11」;
//! contract 59 4.2; package AIC-S): the last item of the category 에이전트 with its toggle (the
//! kit's, package AIC-TGL), `AI 조작 · 승인 없이 진행(설정 11)` while it is on, the line of an
//! invalid value, the toggle off while the file cannot be used, and the input check of the
//! appearance fields that the AI operation `set_setting` calls: the same reason as the window's
//! field for the same input.

use super::*;
use gpui::{Modifiers, TestAppContext};
use hbs_ui::UiLanguage;
use hbs_ui::icons::Icon;
use hbs_view_settings::{
    APPEARANCE_SETTINGS, AppearanceSetting, FieldRefusal, SettingChange, SettingsCategory,
    appearance_change, controls_unavailable_in, field_refusal, refused_text_in,
};
use hbs_workspace::{SettingKey, SettingState, SettingsFile, SettingsSnapshot};

use crate::support::SettingsHarness;

const KEY: SettingKey = SettingKey::AgentOperationsWithoutApproval;

/// The agent items the window draws, after choosing their category.
fn agents(h: &mut SettingsHarness) -> Vec<ItemFrame> {
    items_of(h, SettingsCategory::Agents)
}

/// Reads `bytes` as the settings file and draws.
fn reread(h: &mut SettingsHarness, bytes: &[u8]) {
    h.scratch().write_settings(bytes);
    h.update_settings(|settings, cx| settings.reload(cx));
    h.draw();
}

/// The kit's toggle of setting 11 as the last frame drew it: `Some(on)` when the switch of that
/// state is painted beside the item's name, `None` when no switch of the item is painted.
fn drawn_toggle(h: &mut SettingsHarness) -> Option<bool> {
    let on =
        h.cx.debug_bounds("toggle:on:AI 조작을 승인 없이 진행")
            .is_some();
    let off =
        h.cx.debug_bounds("toggle:off:AI 조작을 승인 없이 진행")
            .is_some();
    assert!(!(on && off), "one switch");
    (on || off).then_some(on)
}

/// Catches setting 11 drawn in another place than last in 에이전트, a toggle on for anything but
/// `true`, a control that is not the kit's toggle in the state of the value, a missing or iconless
/// `AI 조작 · 승인 없이 진행(설정 11)` while it is on, an invalid value without its raw text,
/// reason and `꺼짐으로 다룸`, and the item left out of the banner of invalid values.
#[gpui::test]
fn setting_11_is_the_last_agent_item_with_its_state_and_lines(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let all = all_items(&mut h);
    assert_eq!(all.len(), 11, "eleven items");
    let drawn = agents(&mut h);
    assert_eq!(drawn.len(), 6);
    assert_eq!(drawn.last(), Some(&toggle_unset()), "unset: off");
    assert_eq!(drawn_toggle(&mut h), Some(false));

    reread(&mut h, b"agent_operations_without_approval = true\n");
    let on = item(&mut h, KEY);
    assert_eq!(
        on,
        toggle_item(
            toggle(true),
            None,
            None,
            vec![line(ItemLineKind::WithoutApproval, WITHOUT_APPROVAL)]
        )
    );
    assert_eq!(on.lines[0].kind.icon(), Icon::Warning);
    // Drawn as the kit's status label with the Warning icon (`status:{icon}:{text}`).
    assert!(
        h.cx.debug_bounds("status:triangle-alert.svg:AI 조작 · 승인 없이 진행(설정 11)")
            .is_some()
    );
    assert_eq!(drawn_toggle(&mut h), Some(true));
    assert_eq!(h.frame().banners, []);

    reread(&mut h, b"agent_operations_without_approval = false\n");
    assert_eq!(
        item(&mut h, KEY),
        toggle_item(
            toggle(false),
            None,
            Some("쓸 수 없음(이미 기본값임)"),
            vec![]
        )
    );
    assert_eq!(drawn_toggle(&mut h), Some(false));

    reread(&mut h, b"agent_operations_without_approval = \"true\"\n");
    let invalid = item(&mut h, KEY);
    assert_eq!(
        invalid,
        toggle_item(
            toggle(false),
            None,
            None,
            vec![
                line(
                    ItemLineKind::Invalid,
                    "잘못된 값 \"true\": 값의 종류가 맞지 않음"
                ),
                line(ItemLineKind::TreatedAsOff, "꺼짐으로 다룸"),
            ]
        )
    );
    assert_eq!(invalid.lines[1].kind.icon(), Icon::Info);
    assert_eq!(drawn_toggle(&mut h), Some(false), "an invalid value is off");
    assert_eq!(
        h.frame().banners,
        [banner(
            BannerKind::InvalidValues,
            "잘못된 설정: AI 조작을 승인 없이 진행",
            None
        )]
    );
    assert!(!h.snapshot().agent_operations_without_approval());
    h.finish();
}

/// Catches words of setting 11 left in Korean in an English window, and an English line that is
/// not the conversation panel's (`ux.md` 3, package AIC-TGL): the toggle's name, the line while
/// it is on with its Warning icon and the line of an invalid value follow the window's language.
#[gpui::test]
fn setting_11_speaks_the_language_of_the_window(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"agent_operations_without_approval = true\n"));
    h.draw();
    let appearance = h.appearance.clone();
    h.cx.update(|_, cx| {
        appearance.update(cx, |appearance, cx| {
            appearance.set_language(UiLanguage::English, cx)
        })
    });
    h.draw();
    choose(&mut h, SettingsCategory::Agents);
    let on = item(&mut h, KEY);
    assert_eq!(
        on.field,
        FieldFrame::Toggle {
            on: true,
            text: "Proceed with AI operations without approval".into()
        }
    );
    assert_eq!(
        on.lines,
        [line(
            ItemLineKind::WithoutApproval,
            "AI operations · Proceeding without approval (setting 11)"
        )]
    );
    assert!(
        h.cx.debug_bounds("toggle:on:Proceed with AI operations without approval")
            .is_some()
    );
    assert!(
        h.cx.debug_bounds(
            "status:triangle-alert.svg:AI operations · Proceeding without approval (setting 11)"
        )
        .is_some()
    );
    reread(&mut h, b"agent_operations_without_approval = 1\n");
    assert_eq!(
        item(&mut h, KEY).lines,
        [
            line(ItemLineKind::Invalid, "Invalid value 1: Wrong value type"),
            line(ItemLineKind::TreatedAsOff, "Treated as off"),
        ]
    );
    h.finish();
}

/// Catches a toggle that writes another key or another value, that does not turn an unset or
/// invalid value on, that writes while it runs without `저장 중`, a kit toggle whose press does not
/// reach the view, and `기본값으로` that leaves the key: `Space` and `Enter` on the toggle write
/// `true` and `false` in turn, a press on its switch writes the other state, only that key's
/// token changes, and `기본값으로` removes the key's line.
#[gpui::test]
fn the_toggle_writes_only_its_key_and_reset_removes_it(cx: &mut TestAppContext) {
    let before = concat!(
        "# 설정\n",
        "theme_mode = \"dark\" # 어두운 테마\n",
        "buffer_font_size = 14\n",
    );
    let mut h = SettingsHarness::new(cx, Some(before.as_bytes()));
    h.draw();
    focus_part(&mut h, KEY, Part::Control);
    key_now(&mut h, "space");
    assert_eq!(
        item(&mut h, KEY),
        toggle_item(
            toggle(true),
            None,
            None,
            vec![
                line(ItemLineKind::WithoutApproval, WITHOUT_APPROVAL),
                line(ItemLineKind::Writing, "저장 중"),
            ]
        )
    );
    assert!(h.snapshot().agent_operations_without_approval(), "at once");
    h.draw();
    let on = format!("{before}agent_operations_without_approval = true\n");
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(on.as_bytes()));
    h.key("enter");
    let off = format!("{before}agent_operations_without_approval = false\n");
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(off.as_bytes())
    );
    assert_eq!(item(&mut h, KEY).field, toggle(false));
    h.key("space");
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(on.as_bytes()));
    press(&mut h, KEY, Part::Reset);
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(before.as_bytes())
    );
    assert_eq!(item(&mut h, KEY), toggle_unset());
    // A press on the switch: the other state, then back. The window is made tall enough for
    // the last item to stand inside it, where a press reaches it.
    h.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    h.draw();
    for (switch, after) in [
        ("toggle:off:AI 조작을 승인 없이 진행", &on),
        ("toggle:on:AI 조작을 승인 없이 진행", &off),
    ] {
        let Some(place) = h.cx.debug_bounds(switch) else {
            panic!("{switch} was not painted")
        };
        h.cx.simulate_click(place.center(), Modifiers::none());
        h.draw();
        assert_eq!(
            h.scratch().settings_bytes().as_deref(),
            Some(after.as_bytes())
        );
    }
    // From an invalid value the toggle turns the setting on.
    reread(&mut h, b"agent_operations_without_approval = \"true\"\n");
    focus_part(&mut h, KEY, Part::Control);
    h.key("space");
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"agent_operations_without_approval = true\n"[..])
    );
    h.finish();
}

/// Catches a toggle that shows a state or can be pressed while the file was not read or
/// cannot be used (a value guessed on or off: no switch is drawn, only the item's name), a
/// press that writes such a file, and an availability for the AI's `set_setting`
/// (`controls_unavailable_in`) that is not the reason the window's control shows.
#[gpui::test]
fn the_toggle_is_off_while_the_file_cannot_be_used(cx: &mut TestAppContext) {
    let twice =
        b"agent_operations_without_approval = true\nagent_operations_without_approval = true\n";
    let mut h = SettingsHarness::new(cx, Some(twice));
    assert_eq!(h.snapshot().file, SettingsFile::NotRead);
    choose_with(&mut h, SettingsCategory::Agents, key_now);
    assert_eq!(
        item(&mut h, KEY),
        toggle_item(
            FieldFrame::Hidden,
            Some(OFF_PENDING),
            Some(OFF_PENDING),
            vec![]
        )
    );
    let unavailable =
        |h: &mut SettingsHarness| controls_unavailable_in(UiLanguage::Korean, &h.snapshot().file);
    assert_eq!(unavailable(&mut h).as_deref(), Some(OFF_PENDING));
    h.draw();
    assert!(matches!(h.snapshot().file, SettingsFile::Broken(_)));
    let off = toggle_item(FieldFrame::Hidden, Some(OFF_FILE), Some(OFF_FILE), vec![]);
    assert_eq!(item(&mut h, KEY), off);
    assert_eq!(drawn_toggle(&mut h), None, "no state is drawn");
    assert!(h.cx.debug_bounds("text:AI 조작을 승인 없이 진행").is_some());
    assert_eq!(unavailable(&mut h).as_deref(), Some(OFF_FILE));
    assert_eq!(
        controls_unavailable_in(UiLanguage::English, &h.snapshot().file).as_deref(),
        Some("Unavailable (settings file error)")
    );
    focus_part(&mut h, KEY, Part::Control);
    h.key("space");
    h.key("enter");
    assert_eq!(h.scratch().settings_bytes().as_deref(), Some(&twice[..]));
    assert_eq!(item(&mut h, KEY), off);
    assert!(!h.snapshot().agent_operations_without_approval());
    // A readable file: the controls are on, and so is the AI's `set_setting`.
    reread(&mut h, b"agent_operations_without_approval = true\n");
    assert_eq!(unavailable(&mut h), None);
    assert_eq!(item(&mut h, KEY).disabled, None);
    h.finish();
}

/// What one input did: the reason shown (or none), the key's value and the file's bytes.
type Outcome = (Option<String>, SettingState, Option<Vec<u8>>);

fn outcome(h: &mut SettingsHarness, key: SettingKey, refused: Option<String>) -> Outcome {
    let snapshot: std::sync::Arc<SettingsSnapshot> = h.snapshot();
    (
        refused,
        snapshot.values[key.index()].clone(),
        h.scratch().settings_bytes(),
    )
}

/// Catches an input check of the AI's `set_setting` that differs from the window's field
/// (`hbs_view_settings.md` 「설정 11」, plan J7): for each input of each appearance setting the
/// text through the field and the text through `appearance_change` with the service's answer
/// worded by `field_refusal` give the same reason, the same value and the same bytes. The
/// inputs take every way of the check: a value it takes, an empty text (a reset), a word or a
/// number it refuses, a size it passes on and the workspace refuses.
#[gpui::test]
fn the_appearance_check_gives_the_reason_the_field_gives(cx: &mut TestAppContext) {
    let before = concat!(
        "language = \"en\"\n",
        "theme_mode = \"light\"\n",
        "ui_font_size = 16\n",
        "content_font_size = 14\n",
    )
    .as_bytes();
    let inputs: [(AppearanceSetting, &str); 13] = [
        (AppearanceSetting::Language, "ko"),
        (AppearanceSetting::Language, "fr"),
        (AppearanceSetting::Language, "KO"),
        (AppearanceSetting::Language, ""),
        (AppearanceSetting::ThemeMode, "dark"),
        (AppearanceSetting::ThemeMode, ""),
        (AppearanceSetting::UiFontSize, "18"),
        (AppearanceSetting::UiFontSize, "40"),
        (AppearanceSetting::UiFontSize, " 18"),
        (AppearanceSetting::UiFontSize, "열여덟"),
        (AppearanceSetting::UiFontSize, "99999999999"),
        (AppearanceSetting::ContentFontSize, "11"),
        (AppearanceSetting::ContentFontSize, ""),
    ];
    let covered: Vec<AppearanceSetting> = APPEARANCE_SETTINGS
        .iter()
        .copied()
        .filter(|setting| inputs.iter().any(|(each, _)| each == setting))
        .collect();
    assert_eq!(covered, APPEARANCE_SETTINGS, "every appearance setting");
    let mut h = SettingsHarness::new(cx, Some(before));
    h.draw();
    let mut refusals = 0;
    for (setting, typed) in inputs {
        let key = setting.key();
        // Through the window's field.
        reread(&mut h, before);
        enter(&mut h, key, typed);
        h.draw();
        let shown = item(&mut h, key)
            .lines
            .into_iter()
            .find(|line| line.kind == ItemLineKind::Refused)
            .map(|line| line.text.to_string());
        let field = outcome(&mut h, key, shown);
        // Through the AI's check and the service, as the assembly will call them.
        reread(&mut h, before);
        let answer: Result<(), FieldRefusal> =
            appearance_change(setting, typed).and_then(|change| {
                h.update_settings(|settings, cx| match change {
                    SettingChange::Set(value) => settings.set(key, value, cx),
                    SettingChange::Reset => settings.reset(key, cx),
                })
                .map_err(|error| field_refusal(&error))
            });
        h.draw();
        let reason = answer
            .err()
            .map(|refusal| refused_text_in(UiLanguage::Korean, &refusal));
        refusals += usize::from(reason.is_some());
        let operation = outcome(&mut h, key, reason);
        assert_eq!(operation, field, "{setting:?} {typed:?}");
    }
    assert!(matches!(
        appearance_change(AppearanceSetting::ThemeMode, "Dark"),
        Err(FieldRefusal::Invalid(
            hbs_workspace::SettingFault::UnknownWord
        ))
    ));
    assert_eq!(refusals, 7, "the refusals of the inputs");
    h.finish();
}
