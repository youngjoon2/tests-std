//! The end of the bench's drivers and their locks (`hbs_cli.md` 「꾸러미 SIM-REAP」): every path
//! that holds equipment (a run, an open bench, a probe, a safing) ends in `DriverHost::finish`.
//! The driver is the replay peer of `hbs_testkit`, its address one for documents.
use super::DriverHost;
use crate::peer::{replay_peer, supervised};
use crate::{MachineLocks, SystemProcesses};
use hbs_link::{
    ControlRequest, EndpointRole,
    fixtures::{PracticeEndpoint, practice},
};
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_schema::{Spanned, fixtures::name, language::LocalizedText};
use hbs_testkit::peer::{journal_path, script_path};
use hbs_wire::device;
use std::{fs, time::Duration};

/// Bounds a step that must come; nothing waits it out.
const LONG: Duration = Duration::from_secs(60);

/// A driver that exits at its first request.
const EXITS: &str = "hbs-transcript 1 exits at its first request\n> any\n! exit 0\n";
/// A driver that ignores its first request and the end of its input.
const LINGERS: &str = "hbs-transcript 1 ignores the end of its input\n! linger\n";

/// A refusal as the Korean console says it and as the app gets its reason.
#[derive(Debug, PartialEq)]
struct Refused {
    console: String,
    reason: Option<LocalizedText>,
}

/// The refusal of a driver whose end is said as `english` and `korean`.
fn refused(english: &str, korean: &str) -> Refused {
    let korean = format!("장비 프로세스 종료 확인 못 함: driver: {korean}");
    Refused {
        console: korean.clone(),
        reason: Some(LocalizedText {
            english: format!("Could not confirm device process termination: driver: {english}"),
            korean,
        }),
    }
}

/// A driver with `script` under a lock of its own, asked to shut down and then finished with
/// `limit` after a piece of work that went well: what `finish` gives (its error as
/// [`Refused`]), and whether the lock is still held. With `held`, the driver's job has a member whose end
/// the test holds; with `exits`, the driver process is seen to exit before `finish`.
fn finished(
    label: &str,
    script: &str,
    held: bool,
    exits: bool,
    limit: Duration,
) -> (Result<&'static str, Refused>, bool) {
    let folder = std::env::current_dir().unwrap().join(label);
    fs::create_dir_all(&folder).unwrap();
    let executable = folder.join("driver.exe");
    fs::copy(replay_peer(), &executable).unwrap();
    fs::write(script_path(&executable), script).unwrap();
    let driver = name("driver");
    let mut link = practice(vec![(
        driver.clone(),
        PracticeEndpoint::ScriptedPeer {
            script: script_path(&executable),
            journal: journal_path(&executable),
            executable,
        },
        EndpointRole::Simulator,
    )])
    .unwrap();
    let stamp = link.process_stamp(&driver).unwrap();
    let member = held.then(|| hbs_testkit::hold_member(stamp.pid));
    link.control(&driver, ControlRequest::Shutdown).unwrap();
    if exits {
        assert_eq!(link.exited(&driver, LONG), Ok(true));
    }

    let root = StoreRoot::new(folder.join("machine")).unwrap();
    let mut device = hbs_bench::fixtures::bench_desk3().devices.remove(0);
    device.address = Some(Spanned {
        value: hbs_bench::Address {
            transport: name("tcp"),
            rest: "192.0.2.1:1234".into(),
        },
        range: hbs_text::ByteRange { start: 0, end: 0 },
    });
    let key = machine::DeviceKey::for_device(&device).unwrap().unwrap();
    let owner = crate::machine_owner("EXAMPLE_REAP".into()).unwrap();
    let locks = MachineLocks::acquire(&root, &[key], owner.clone(), &mut SystemProcesses).unwrap();
    let mut host = DriverHost::rehearsal(link, owner, locks);
    host.bounds.push((
        driver,
        device::Initialized {
            protocol: hbs_wire::PROTOCOL,
            adapter: device::PeerInfo {
                name: "EXAMPLE".into(),
                version: "0".into(),
            },
            manifest_sha256: String::new(),
            eof_deadline_ms: Some(u64::try_from(limit.as_millis()).unwrap()),
            latency_bound_ms: None,
        },
    ));
    let result = host
        .finish(Ok("done"), &mut Vec::new())
        .map_err(|error| Refused {
            console: crate::text::bench_error(&error),
            reason: super::service::control_reason(&error),
        });
    let locked = !machine::MachineStore::open_writer(root)
        .unwrap()
        .device_locks()
        .unwrap()
        .is_empty();
    drop(member);
    (result, locked)
}

/// A driver that exited while its job still holds another process: that process may hold the
/// device, so the work does not succeed and the lock stays, and the driver is not said to
/// run. The slips: the lock released or the work taken for a success once the driver alone
/// exited, the exited driver said to run, the app's English reason in the console's Korean.
#[test]
fn a_driver_that_exited_with_a_member_of_its_job_left_keeps_the_lock() {
    crate::presentation::korean_transcript();
    if supervised("bench::reap::a_driver_that_exited_with_a_member_of_its_job_left_keeps_the_lock")
    {
        return;
    }
    assert_eq!(
        finished("left", EXITS, true, true, Duration::ZERO),
        (
            Err(refused(
                "Exit code 0 · End of remaining processes and output unconfirmed after the limit",
                "종료 코드 0 · 한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함",
            )),
            true
        )
    );
    // Without that member the same driver's end is confirmed and the lock released.
    assert_eq!(
        finished("alone", EXITS, false, true, LONG),
        (Ok("done"), false)
    );
}

/// A driver that runs on is said to run, in the words there were, and the lock stays, also
/// when its job holds another process. The slips: a running driver said to have exited, its
/// lock released, the app's English reason in the console's Korean.
#[test]
fn a_driver_that_runs_on_is_said_to_run_and_keeps_the_lock() {
    crate::presentation::korean_transcript();
    if supervised("bench::reap::a_driver_that_runs_on_is_said_to_run_and_keeps_the_lock") {
        return;
    }
    for (label, held) in [("alone", false), ("member", true)] {
        assert_eq!(
            finished(label, LINGERS, held, false, Duration::ZERO),
            (Err(refused("still running", "아직 실행 중")), true)
        );
    }
}
