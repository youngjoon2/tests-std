//! The search field (49.8; `ux.md` 11 "검색"): a query that matches names, one that matches
//! only descriptions, one that matches nothing, a category that empties the search, and a
//! Hangul composition that does not filter.

use super::*;
use gpui::{EntityInputHandler, TestAppContext};
use hbs_view_settings::SettingsCategory;
use hbs_workspace::SettingKey;

use crate::support::SettingsHarness;

/// The keys of the items the last frame drew.
fn drawn(h: &mut SettingsHarness) -> Vec<SettingKey> {
    h.frame().items.iter().map(|item| item.key).collect()
}

/// Types `query` into the search field.
fn search_for(h: &mut SettingsHarness, query: &str) {
    let search = h.view_focus();
    h.focus(&search);
    put(h, query);
}

/// Catches a search that looks at one category only, at the names only, that ranks or
/// reorders the items, that shows nothing instead of `일치하는 설정 없음`, and a category that
/// keeps the query.
#[gpui::test]
fn the_search_shows_the_items_whose_name_or_description_match(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    assert_eq!(
        drawn(&mut h),
        [
            SettingKey::Language,
            SettingKey::ThemeMode,
            SettingKey::ButtonDepth,
            SettingKey::UiFontSize,
            SettingKey::ContentFontSize
        ]
    );
    // A query on the names of two items of one category.
    search_for(&mut h, "글꼴");
    let frame = h.frame();
    assert_eq!(frame.query.as_ref(), "글꼴");
    assert_eq!(
        drawn(&mut h),
        [SettingKey::UiFontSize, SettingKey::ContentFontSize]
    );
    assert_eq!(h.frame().empty, None);
    // A query of the other category: the Korean descriptions of two agent items hold it, and
    // the English names of all five and the English description of the UI font size do; the
    // search looks at both languages (FR-UXA-51). The English name of setting 11 holds its
    // letters scattered ("Proceed with AI operations without").
    search_for(&mut h, "PATH");
    assert_eq!(
        drawn(&mut h),
        [
            SettingKey::UiFontSize,
            SettingKey::ClaudePath,
            SettingKey::CodexNodePath,
            SettingKey::CodexEntryPath,
            SettingKey::CodexCliPath,
            SettingKey::CopilotPath,
            SettingKey::AgentOperationsWithoutApproval
        ]
    );
    // Setting 11 by a word of its name (package AIC-S).
    search_for(&mut h, "승인");
    assert_eq!(drawn(&mut h), [SettingKey::AgentOperationsWithoutApproval]);
    // A word shared by appearance and agent descriptions keeps both categories in table order.
    search_for(&mut h, "입");
    assert_eq!(
        drawn(&mut h),
        [
            SettingKey::Language,
            SettingKey::ButtonDepth,
            SettingKey::UiFontSize,
            SettingKey::ContentFontSize,
            SettingKey::CodexNodePath,
            SettingKey::CodexEntryPath,
            SettingKey::CodexCliPath,
        ]
    );
    // Only agent path descriptions mention that a path is empty.
    search_for(&mut h, "비었으면");
    assert_eq!(
        drawn(&mut h),
        [
            SettingKey::ClaudePath,
            SettingKey::CodexNodePath,
            SettingKey::CodexEntryPath,
            SettingKey::CodexCliPath,
            SettingKey::CopilotPath
        ]
    );
    // Nothing matches.
    search_for(&mut h, "xyz");
    let frame = h.frame();
    assert_eq!(frame.items, []);
    assert_eq!(frame.empty.as_deref(), Some("일치하는 설정 없음"));
    // A category empties the search and shows its items.
    choose(&mut h, SettingsCategory::Agents);
    let frame = h.frame();
    assert_eq!(frame.query.as_ref(), "");
    assert_eq!(frame.empty, None);
    assert_eq!(
        drawn(&mut h),
        [
            SettingKey::ClaudePath,
            SettingKey::CodexNodePath,
            SettingKey::CodexEntryPath,
            SettingKey::CodexCliPath,
            SettingKey::CopilotPath,
            SettingKey::AgentOperationsWithoutApproval
        ]
    );
    assert_eq!(
        frame
            .categories
            .iter()
            .map(|category| category.chosen)
            .collect::<Vec<_>>(),
        [false, true, false]
    );
    h.finish();
}

/// Catches a search that filters on the letters of a composition (they are not the field's
/// confirmed value) and one that does not filter on what the input method commits.
#[gpui::test]
fn a_hangul_composition_does_not_filter_until_it_is_committed(cx: &mut TestAppContext) {
    let widgets = Widgets::watch(cx);
    let mut h = SettingsHarness::new(cx, None);
    h.draw();
    let input = widgets.search(&mut h);
    let search = h.view_focus();
    h.focus(&search);
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "ㅋ", Some(1..1), window, cx)
        })
    });
    h.draw();
    assert_eq!(
        h.read(|_, cx| input.read(cx).composition().map(str::to_owned)),
        Some("ㅋ".to_owned())
    );
    let frame = h.frame();
    assert_eq!(frame.query.as_ref(), "");
    assert_eq!(frame.items.len(), 5);
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "글", window, cx)
        })
    });
    h.draw();
    assert_eq!(h.frame().query.as_ref(), "글");
    assert_eq!(
        drawn(&mut h),
        [SettingKey::UiFontSize, SettingKey::ContentFontSize]
    );
    h.finish();
}
