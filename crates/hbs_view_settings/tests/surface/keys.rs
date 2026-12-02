//! The keys of the settings window (S2-CG plan 7.3, G-3): the copy test, the evidence tests
//! against the key table of reference 3.2 and `ux.md` 11, and the binding.

use super::{REFERENCE, REFERENCE_3_2, UX, UX_11};
use crate::support::{code_spans, section, spec_table};
use gpui::{Keystroke, TestAppContext};
use hbs_view_settings::{
    SETTINGS_ACTIONS, SETTINGS_CONTEXT, SETTINGS_SEARCH_KEYMAP, SettingsAction,
};

/// The hand-written copy of `SETTINGS_SEARCH_KEYMAP`, each row with its evidence: the cell
/// "동작" of the row of the key table of reference 3.2 that gives the key.
fn expected_keymap() -> [(&'static str, SettingsAction, &'static str); 3] {
    [
        ("ctrl-f", SettingsAction::FocusSearch, "검색"),
        ("escape", SettingsAction::Close, "창 닫기"),
        ("ctrl-w", SettingsAction::Close, "창 닫기"),
    ]
}

/// A key as `ux.md` writes it (`Ctrl+F`), in the keymap's spelling (`ctrl-f`).
fn normalized(key: &str) -> String {
    key.trim().to_lowercase().replace('+', "-")
}

#[test]
fn the_keymap_equals_its_hand_written_copy() {
    let copy: Vec<_> = expected_keymap()
        .into_iter()
        .map(|(key, action, _)| (key, action))
        .collect();
    assert_eq!(SETTINGS_SEARCH_KEYMAP.to_vec(), copy);
    assert_eq!(SETTINGS_CONTEXT, "HbsSettings");
}

#[test]
fn every_key_is_a_row_of_the_key_table_of_reference_3_2() {
    let table = spec_table(REFERENCE, REFERENCE_3_2).unwrap();
    assert_eq!(table.header, ["키", "동작", "출처"]);
    for (key, _, does) in expected_keymap() {
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|row| code_spans(&row[0]).contains(&key))
            .collect();
        assert_eq!(rows.len(), 1, "{key}: one row of reference 3.2 gives it");
        assert_eq!(rows[0][1], does, "{key}");
        assert_eq!(
            code_spans(&rows[0][2]).len(),
            1,
            "{key}: the row names its source"
        );
    }
    // `ctrl-f` is the search key inside the settings window, not Zed's other `ctrl-f`.
    let search = table
        .rows
        .iter()
        .find(|row| code_spans(&row[0]) == ["ctrl-f"])
        .unwrap();
    assert!(search[0].starts_with("창 안 "), "{}", search[0]);
}

#[test]
fn every_key_is_a_key_of_ux_11() {
    let screen = section(UX, UX_11);
    let keys: Vec<String> = screen
        .lines()
        .flat_map(code_spans)
        .map(normalized)
        .collect();
    for (key, _, _) in expected_keymap() {
        assert!(
            keys.contains(&key.to_owned()),
            "{key} is not a key of ux.md 11"
        );
    }
    assert!(screen.contains("`Escape`와 `Ctrl+W`로 닫는다"));
    assert!(screen.contains("검색 칸(`Ctrl+F`)"));
}

#[test]
fn the_zed_keys_of_the_settings_window_not_taken_are_rows_of_reference_3_2() {
    // `hbs_view_settings.md`, "가져오지 않는 Zed의 키": the window's `ctrl-,` (the JSON of
    // the current file) and `ctrl-1` to `ctrl-0` (user and project files; one layer here).
    let table = spec_table(REFERENCE, REFERENCE_3_2).unwrap();
    for (cell, does) in [
        ("창 안 `ctrl-,`", "지금 파일의 JSON 열기"),
        ("창 안 `ctrl-1`~`ctrl-0`", "사용자·프로젝트 파일 전환"),
    ] {
        let row = table
            .rows
            .iter()
            .find(|row| row[0] == cell)
            .unwrap_or_else(|| panic!("no row {cell}"));
        assert_eq!(row[1], does);
        for key in code_spans(cell) {
            assert!(
                SETTINGS_SEARCH_KEYMAP
                    .iter()
                    .all(|(bound, _)| *bound != key),
                "{key}"
            );
        }
    }
}

#[gpui::test]
fn the_built_keys_bind_each_key_once_in_the_settings_context(cx: &mut TestAppContext) {
    // Contract change KEY-C: the ids of the two actions are those of `hbs_keymap.md` 12.1.
    assert_eq!(
        SETTINGS_ACTIONS.map(|(id, action, _)| (id, action)),
        [
            ("settings.search.focus", SettingsAction::FocusSearch),
            ("settings.window.close", SettingsAction::Close),
        ]
    );
    cx.update(|cx| {
        crate::support::bind_settings_keys(cx);
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        assert_eq!(keymap.bindings().len(), SETTINGS_SEARCH_KEYMAP.len());
        for (key, action) in SETTINGS_SEARCH_KEYMAP {
            let expected = Keystroke::parse(key).unwrap();
            let bound: Vec<_> = keymap
                .bindings()
                .filter(|binding| {
                    binding
                        .keystrokes()
                        .iter()
                        .map(|keystroke| keystroke.inner())
                        .eq([&expected])
                })
                .collect();
            assert_eq!(bound.len(), 1, "{key}");
            let name = match action {
                SettingsAction::FocusSearch => "hbs_view_settings::FocusSearch",
                SettingsAction::Close => "hbs_view_settings::Close",
            };
            assert_eq!(bound[0].action().name(), name, "{key}");
            assert_eq!(
                bound[0].predicate().map(|p| p.to_string()).as_deref(),
                Some(SETTINGS_CONTEXT),
                "{key}"
            );
        }
    });
}
