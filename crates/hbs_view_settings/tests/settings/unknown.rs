//! The keys this version does not know (49.7; `ux.md` 11 "모르는 키"; PF-2).

use super::*;
use gpui::TestAppContext;
use hbs_view_settings::SettingsCategory;
use hbs_workspace::SETTINGS_MAX_BYTES;

use crate::support::SettingsHarness;

/// Catches a list of unknown keys that builds a row per key (a file of the size limit holds
/// tens of thousands), that is hidden by a category or a search, and rows that are not the
/// file's keys in its order.
#[gpui::test]
fn many_unknown_keys_build_only_the_rows_the_list_shows(cx: &mut TestAppContext) {
    const KEYS: usize = 50_000;
    let mut text = String::new();
    for index in 0..KEYS {
        text.push_str(&format!("k{index:05} = {index}\n"));
    }
    assert!(text.len() <= SETTINGS_MAX_BYTES);
    let mut h = SettingsHarness::new(cx, Some(text.as_bytes()));
    h.draw();
    assert_eq!(h.snapshot().unknown.len(), KEYS);
    for category in [SettingsCategory::Appearance, SettingsCategory::Agents] {
        choose(&mut h, category);
        let unknown = h.frame().unknown.unwrap();
        assert_eq!(unknown.count, KEYS);
        assert_eq!(unknown.constructed, unknown.rows.len());
        assert!(
            unknown.constructed > 0 && unknown.constructed < 100,
            "{} rows built",
            unknown.constructed
        );
        let first = unknown.rows.iter().find(|row| row.index == 0).unwrap();
        assert_eq!((first.key.as_ref(), first.raw.as_ref()), ("k00000", "0"));
        for row in &unknown.rows {
            assert_eq!(row.key.as_ref(), format!("k{:05}", row.index));
            assert_eq!(row.raw.as_ref(), row.index.to_string());
        }
        // BB3-UI F1 (`ux.md` 4, J57): more keys than the list's rows scroll with the kit's bar.
        let bar = h.read(|view, cx| view.unknown_scrollbar(cx));
        assert!(bar.is_some_and(|bar| bar.content > bar.viewport), "{bar:?}");
    }
    // A search that matches nothing leaves the list.
    let search = h.view_focus();
    h.focus(&search);
    put(&mut h, "xyz");
    let frame = h.frame();
    assert_eq!(frame.items, []);
    assert_eq!(frame.unknown.map(|unknown| unknown.count), Some(KEYS));
    h.finish();
}
