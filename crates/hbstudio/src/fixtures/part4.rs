//! Independent copy from contract 49.33 and the example in design chapter 14.
pub fn expected_commands_stage4() -> [(&'static str, &'static str); 3] {
    [
        ("shell.run.start", "실행: 실행 시작"),
        ("shell.run.stop", "실행: 정지"),
        ("shell.run.rerun", "실행: 마지막 실행 다시"),
    ]
}
pub const PANELS: [&str; 2] = ["hbstudio.panel.run", "hbstudio.panel.results"];
pub const TEST_TITLES: [&str; 2] = ["Boot banner and current", "Marker in RAM"];
pub const SIMULATED_STAGE: &str = "시뮬레이션 실행";
pub const PASS: &str = "통과";
pub const SOURCE: &str = "시뮬레이션";
pub const TEST_PATH: &str = "tests/boot.hbt";
pub const DUT_PATH: &str = "duts/ecu_a.dut.toml";
/// The saved edit adds this single line after the original final newline.
pub const SAVED_SUFFIX: &str = "# bench note\n";
/// Inserting this line before the linked test declaration shifts its source line down one.
pub const MOVED_PREFIX: &str = "# run note\n";
pub const FIRST_TEST_LINE: usize = 17;
