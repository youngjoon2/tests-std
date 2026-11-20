//! The skeleton binary refuses to start before it serves (`hbs_sim.md` section 24, exit code
//! 2), with no arguments and with the inputs of `pass` in an input store named by digest.
//! The slip it catches: a skeleton that exits 0 or writes on stdout, which a host would take
//! for a simulator that served. The implementation package replaces this module with the
//! tests of section 26.

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, TEXT_SIM_BOARD_A, digest_dut_board_a, digest_sim_board_a,
};
use hbs_catalog::fixtures::{TEXT_SUPPLY_V1, digest_supply_v1};
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, run_bounded, supervise};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Limits of the supervised test. Bounds only a broken run; nothing asserts on time (TS-14).
const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// Limits of one `hbs-sim.exe` run inside the worker.
const PROGRAM: Limits = Limits {
    case: Duration::from_secs(30),
    reap: Duration::from_secs(10),
};

/// Stores `text` as the input store does (file name: the 64 hex digits of its digest) and
/// returns the four arguments that pass it as an input of `kind`.
fn input(store: &Path, kind: &str, text: &str, digest: &Digest) -> [OsString; 4] {
    let path = store.join(digest.hex());
    fs::write(&path, text.as_bytes()).unwrap();
    [
        OsString::from("--input"),
        OsString::from(kind),
        OsString::from(digest.as_str()),
        path.into_os_string(),
    ]
}

#[test]
fn the_skeleton_refuses_to_start_and_writes_nothing_on_stdout() {
    if supervise(
        "skeleton::the_skeleton_refuses_to_start_and_writes_nothing_on_stdout",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let program = Path::new(env!("CARGO_BIN_EXE_hbs-sim"));
    // The worker's working folder is its case folder; the supervisor removes it on success.
    let case = std::env::current_dir().unwrap();
    let store = case.join("inputs");
    fs::create_dir(&store).unwrap();
    let pass: Vec<OsString> = [
        input(&store, "type", TEXT_SUPPLY_V1, &digest_supply_v1()),
        input(&store, "dut", TEXT_DUT_BOARD_A, &digest_dut_board_a()),
        input(&store, "sim", TEXT_SIM_BOARD_A, &digest_sim_board_a()),
    ]
    .into_iter()
    .flatten()
    .collect();
    for args in [Vec::new(), pass] {
        let run = run_bounded(program, &args, &case, b"", PROGRAM);
        assert_eq!(run.exit_code, Some(2), "{args:?}");
        assert!(run.stdout.is_empty(), "{args:?}: stdout {:?}", run.stdout);
        assert!(!run.stderr.is_empty(), "{args:?}: a message on stderr");
    }
}
