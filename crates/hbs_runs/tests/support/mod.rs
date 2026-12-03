//! N owns all wire bytes. The list is shared by stage-three protocol probes and session scenarios.
use hbs_testkit::peer;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The engine session generation as a start reads it from the station: no run monitor yet, so
/// the run's own is the station's first (MON-FIX2).
pub fn session(generation: u64) -> hbs_runs::StartSession {
    hbs_runs::StartSession {
        generation,
        monitor_from: 1,
    }
}

pub const SCRIPTS: &[(&str, &str)] = &[
    (
        "handshake",
        include_str!("../../../../fixtures/s3/control/c_handshake.transcript"),
    ),
    (
        "boot",
        include_str!("../../../../fixtures/s3/control/c_s1_boot.transcript"),
    ),
    (
        "stop",
        include_str!("../../../../fixtures/s3/control/c_stop.transcript"),
    ),
    (
        "digest",
        include_str!("../../../../fixtures/s3/control/c_digest.transcript"),
    ),
    (
        "refused",
        include_str!("../../../../fixtures/s3/control/c_refused.transcript"),
    ),
    (
        "engine_lost",
        include_str!("../../../../fixtures/s3/control/c_engine_lost.script"),
    ),
    (
        "outcome_unknown",
        include_str!("../../../../fixtures/s3/control/c_outcome_unknown.script"),
    ),
    (
        "heartbeat",
        include_str!("../../../../fixtures/s3/control/c_heartbeat.script"),
    ),
];
pub fn built(name: &str) -> PathBuf {
    let executable =
        std::env::current_exe().unwrap_or_else(|error| panic!("test executable: {error}"));
    let deps = executable
        .parent()
        .unwrap_or_else(|| panic!("test executable lives in deps"));
    deps.parent()
        .unwrap_or_else(|| panic!("build directory"))
        .join(name)
}
pub fn replay(dir: &Path, script: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap_or_else(|error| panic!("scratch replay directory: {error}"));
    let program = dir.join("hbs.exe");
    fs::copy(built("hbs-peer.exe"), &program)
        .unwrap_or_else(|error| panic!("built replay peer: {error}"));
    fs::write(peer::script_path(&program), script)
        .unwrap_or_else(|error| panic!("scratch replay script: {error}"));
    program
}
