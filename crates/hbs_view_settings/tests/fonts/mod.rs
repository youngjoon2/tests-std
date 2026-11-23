//! Settings-window font scenarios (contract 49.18).
use hbs_view_settings::SettingsFrame;

#[test]
fn an_unpainted_settings_frame_has_no_recorded_font_metrics() {
    assert_eq!(SettingsFrame::default().metrics, None);
}
