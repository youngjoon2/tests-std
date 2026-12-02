#![cfg(test)]

use crate::{
    ConsoleSignal, HostLimits, InputRef, Install, RunRequest,
    run_bridge::{RunBridge, Signal},
};
use hbs_record::EventBody;
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

const STOP: &str = include_str!("../../../../../fixtures/s3/control/stop_safe_sim.script");
const SAFE: &str = include_str!("../../../../../fixtures/s3/control/cancel_safe_sim.script");

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

struct Inject {
    bridge: Arc<RunBridge>,
    signal: Option<Signal>,
    bytes: Vec<u8>,
}
impl Write for Inject {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        if self
            .bytes
            .windows(b"EXAMPLE_CONTROL_READY".len())
            .any(|bytes| bytes == b"EXAMPLE_CONTROL_READY")
            && let Some(signal) = self.signal.take()
        {
            self.bridge.signal(signal);
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn run(case: &str, signal: Signal, script: &str) -> Vec<EventBody> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let folder = std::env::current_dir().unwrap().join(case);
    let install = folder.join("install");
    let project = folder.join("project");
    // The scripts cite the type-set digest of the frozen std supply, as the tests that install
    // the frozen product with them do (`tests/control`, `tests/fx_stop`): the supply of the
    // std this build ships declares its protecting groups and has other bytes (FX-D26).
    copy_tree(
        &root.join("fixtures/s4/frozen-product/packs"),
        &install.join("packs"),
    );
    copy_tree(&root.join("fixtures/s1/project"), &project);
    let test = std::env::current_exe().unwrap();
    let simulator = install.join("hbs-sim.exe");
    fs::copy(
        test.parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("hbs-peer.exe"),
        &simulator,
    )
    .unwrap();
    fs::write(hbs_testkit::peer::script_path(&simulator), script).unwrap();
    let bridge = Arc::new(RunBridge::default());
    let mut err = Inject {
        bridge: bridge.clone(),
        signal: Some(signal),
        bytes: Vec::new(),
    };
    let request = RunRequest {
        tests: vec![InputRef {
            path: project.join("tests/pass.hbt"),
            expected: None,
        }],
        dut: InputRef {
            path: project.join("duts/board_a.dut.toml"),
            expected: None,
        },
        target: hbs_engine::RunTarget::Simulated,
        out: folder.join("runs"),
        selection: hbs_plan::Selection::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
    };
    let result = crate::run::run_observed(
        &request,
        &Install::beside(&install.join("hbs.exe")).with_user_packs(folder.join("user-packs")),
        &HostLimits::PRODUCT,
        "fixture",
        &mut io::sink(),
        &mut err,
        Some(bridge.clone()),
    );
    assert!(
        result.is_ok(),
        "{result:?}: {}",
        String::from_utf8_lossy(&err.bytes)
    );
    assert!(err.signal.is_none(), "the injection point was not reached");
    let started = bridge.identity().unwrap();
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&simulator)).unwrap();
    let actual: Vec<_> = journal
        .lines()
        .filter(|line| !line.starts_with("#"))
        .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
        .collect();
    let expected: Vec<_> = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    assert_eq!(actual, expected);
    let record = hbs_run_store::read_run(Path::new(&started.directory)).unwrap();
    assert!(matches!(
        record.events.last().map(|event| &event.body),
        Some(EventBody::Tail)
    ));
    record
        .events
        .into_iter()
        .map(|event| event.body)
        .filter(|event| !matches!(event, EventBody::Header(_)))
        .collect()
}

#[test]
fn injected_interrupt_matches_stop_and_close_uses_only_safety() {
    if hbs_testkit::supervise(
        "console::tests::flow::injected_interrupt_matches_stop_and_close_uses_only_safety",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let stopped = run("stop", Signal::Stop, STOP);
    for (case, signal) in [
        ("interrupt", ConsoleSignal::Interrupt),
        ("break", ConsoleSignal::Break),
    ] {
        assert_eq!(run(case, Signal::Console(signal), STOP), stopped);
    }
    let closed = run("close", Signal::Console(ConsoleSignal::Close), SAFE);
    assert!(
        !closed.iter().any(
            |event| matches!(event, EventBody::Action(action) if action.verb.as_str() == "off")
        )
    );
    assert!(
        closed
            .iter()
            .any(|event| matches!(event, EventBody::EndState(_)))
    );
}

/// FR-FNB-12: when the console and power notifications cannot be installed (here a second
/// owner in this process), `run_console` says why with the 22.3 line of the engine control in
/// the console language and makes no run. Before the fix the error went back without a word,
/// so `hbs run` ended with 2 and an empty stderr.
#[test]
fn a_console_owner_that_cannot_install_says_why_and_runs_nothing() {
    if hbs_testkit::supervise(
        "console::tests::flow::a_console_owner_that_cannot_install_says_why_and_runs_nothing",
        hbs_testkit::Limits {
            case: Duration::from_secs(60),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    crate::presentation::korean_transcript();
    let held = crate::console::ConsoleGuard::install(Arc::new(RunBridge::default())).unwrap();
    let folder = std::env::current_dir().unwrap();
    let request = RunRequest {
        tests: vec![InputRef {
            path: folder.join("missing.hbt"),
            expected: None,
        }],
        dut: InputRef {
            path: folder.join("missing.dut.toml"),
            expected: None,
        },
        target: hbs_engine::RunTarget::Simulated,
        out: folder.join("runs"),
        selection: hbs_plan::Selection::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
    };
    let mut err = Vec::new();
    let result = crate::run_console(
        &request,
        &Install::beside(&folder.join("hbs.exe")),
        &HostLimits::PRODUCT,
        "fixture",
        &mut io::sink(),
        &mut err,
    );
    assert!(result.is_err());
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "hbs: 엔진 제어: 쓸 수 없음(console owner already exists)\n"
    );
    assert!(!folder.join("runs").exists());
    drop(held);
}
