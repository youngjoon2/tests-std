//! The build the numbers come from (`quality-rules.md` 1: the report states the build): the
//! profile as the compiler's switches show it, and the commit of the worktree's HEAD read
//! from git's own files. No process is started (design 11, rule 3) and no environment
//! variable is read at run time.

/// The profile, read from what the compiler was told. Cargo gives an example no profile name,
/// so the name is read from two switches; [`PROFILE_READING`] says so in the report.
pub fn profile() -> &'static str {
    // `cfg(test)` is set when cargo builds the example as a test harness (`test = true`):
    // `cargo test` uses the test profile, `cargo test --release` the release profile.
    match (cfg!(test), cfg!(debug_assertions)) {
        (true, true) => "test (시험 하네스 빌드, debug_assertions 켜짐)",
        (true, false) => "release (시험 하네스 빌드, debug_assertions 꺼짐)",
        (false, true) => "dev (예 빌드, debug_assertions 켜짐)",
        (false, false) => "release (예 빌드, debug_assertions 꺼짐)",
    }
}

/// How [`profile`] reads the name.
pub const PROFILE_READING: &str = "프로필 이름은 cargo가 예에 주지 않아 시험 하네스 빌드인지와 \
    debug_assertions에서 읽었다. 이 작업공간의 test 프로필은 dev를 그대로 물려받는다";

pub use hbs_testkit::measurement::commit;
