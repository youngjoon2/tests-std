//! Assembly part 4 registrations (contract 49.33).
pub const PANEL_RUN: &str = "hbstudio.panel.run";
pub const PANEL_RESULTS: &str = "hbstudio.panel.results";
pub const RUN_SETTINGS_DIALOG: &str = "hbstudio.dialog.run_settings";
pub const COMMANDS_STAGE4: [(&str, hbs_ui::UiPhrase); 3] = [
    (
        hbs_shell::RUN_START,
        hbs_ui::UiPhrase::new("Run: Start", "실행: 실행 시작"),
    ),
    (
        hbs_shell::RUN_STOP,
        hbs_ui::UiPhrase::new("Run: Stop", "실행: 정지"),
    ),
    (
        hbs_shell::RUN_RERUN,
        hbs_ui::UiPhrase::new("Run: Rerun last run", "실행: 마지막 실행 다시"),
    ),
];
