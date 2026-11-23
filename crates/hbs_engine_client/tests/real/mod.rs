#![cfg(test)]

use super::support::*;
use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_wire::control as c;
use std::{fs, path::Path, time::Duration};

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

/// Catches protocol compatibility that succeeds only against the scripted engine. The
/// actual executable runs the same fixture through its real simulator and produces a tail.
#[test]
fn real_client_runs_boot_through_the_real_engine_and_simulator() {
    if supervised("real::real_client_runs_boot_through_the_real_engine_and_simulator") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let case = std::env::current_dir().unwrap();
    let install = case.join("install");
    let project = case.join("example");
    copy_tree(
        &root.join("fixtures/s4/frozen-product/packs"),
        &install.join("packs"),
    );
    copy_tree(&root.join("fixtures/s2/example"), &project);
    let test = std::env::current_exe().unwrap();
    let built = test.parent().unwrap().parent().unwrap();
    for name in ["hbs.exe", "hbs-sim.exe"] {
        fs::copy(built.join(name), install.join(name)).unwrap();
    }
    let (mut control, mut events) = launched(&install.join("hbs.exe"));
    let hello = block_on(control.handshake_bench(peer_info())).unwrap();
    assert_eq!(hello.protocol, c::CONTROL_PROTOCOL);
    assert_eq!(hello.engine.name, "hbs");
    assert_eq!(
        hello.targets,
        vec![Known::Known(Target::Simulated), Known::Known(Target::Bench)]
    );
    let mut start: StartRequest = request(BOOT, c::Method::Start);
    start.tests[0].path = project.join("tests/s1_boot.hbt").to_str().unwrap().into();
    start.profile_chain[0].path = project.join("duts/ecu_a.dut.toml").to_str().unwrap().into();
    start.output_parent = case.join("runs").to_str().unwrap().into();
    let StartOutcome::Started(started) = block_on(control.start(start)).unwrap() else {
        panic!("no started reply");
    };
    let mut progressed = false;
    loop {
        let event = match hbs_rpc::wait_until(&mut events.next_event(), Duration::from_millis(500))
        {
            Err(_) => {
                block_on(control.heartbeat()).unwrap();
                continue;
            }
            Ok(event) => event.unwrap().unwrap(),
        };
        match event {
            ClientEvent::Progress(progress) => {
                assert_eq!(progress.run, started.run);
                assert!(!progress.frames.is_empty());
                progressed = true;
            }
            ClientEvent::Finished(finished) => {
                assert!(progressed);
                assert!(finished.complete);
                assert_eq!(finished.exit_code, 0);
                assert_eq!(finished.run, started.run);
                assert_eq!(finished.directory, started.directory);
                break;
            }
            other => panic!("{other:?}"),
        }
    }
    let record = fs::read_to_string(Path::new(&started.directory).join("run.jsonl")).unwrap();
    assert_eq!(
        record.lines().last(),
        include_str!("../../../../fixtures/s2/runs/s1_boot.run.jsonl")
            .lines()
            .last()
    );
    block_on(control.shutdown()).unwrap();
    ended(&mut events);
}
