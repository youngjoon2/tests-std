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
