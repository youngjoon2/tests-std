//! Assembly part 4 registrations (contract 49.33).
pub const PANEL_RUN: &str = "hbstudio.panel.run";
pub const PANEL_RESULTS: &str = "hbstudio.panel.results";
pub const RUN_SETTINGS_DIALOG: &str = "hbstudio.dialog.run_settings";
pub const COMMANDS_STAGE4: [(&str, &str); 3] = [
    (hbs_shell::RUN_START, "실행: 실행 시작"),
    (hbs_shell::RUN_STOP, "실행: 정지"),
    (hbs_shell::RUN_RERUN, "실행: 마지막 실행 다시"),
];
