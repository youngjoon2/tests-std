use futures::executor::block_on;
use hbs_engine_client::*;
use hbs_rpc::Message;
use hbs_testkit::{Limits, Role, peer, supervise};
use hbs_wire::{control as c, device::Body};
use std::{path::PathBuf, time::Duration};

pub const HANDSHAKE: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
pub const BOOT: &str = include_str!("../../../../fixtures/s3/control/c_s1_boot.transcript");
pub const DIGEST: &str = include_str!("../../../../fixtures/s3/control/c_digest.transcript");
pub const REFUSED: &str = include_str!("../../../../fixtures/s3/control/c_refused.transcript");
pub const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
pub const HEARTBEAT: &str = include_str!("../../../../fixtures/s3/control/c_heartbeat.script");
pub const LOST: &str = include_str!("../../../../fixtures/s3/control/c_engine_lost.script");
pub const UNKNOWN: &str = include_str!("../../../../fixtures/s3/control/c_outcome_unknown.script");

pub fn supervised(name: &str) -> bool {
    supervise(
        name,
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
}

pub fn install(name: &str, script: impl AsRef<[u8]>) -> PathBuf {
    let directory = std::env::current_dir().unwrap().join(name);
    std::fs::create_dir(&directory).unwrap();
    let executable = directory.join("hbs.exe");
    let test = std::env::current_exe().unwrap();
    let source = test
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    std::fs::copy(source, &executable).unwrap();
    std::fs::write(peer::script_path(&executable), script).unwrap();
    executable
}

pub fn launched(executable: &std::path::Path) -> (EngineControl, ControlEvents) {
    block_on(launch(executable)).unwrap()
}

pub fn peer_info() -> PeerInfo {
    PeerInfo {
        name: "hbstudio".into(),
        version: "test-version".into(),
    }
}

pub fn handshake(control: &mut EngineControl) {
    let received = block_on(control.handshake(peer_info())).unwrap();
    assert_eq!(received.protocol, c::CONTROL_PROTOCOL);
    assert_eq!(received.engine.name, "hbs");
    assert_eq!(received.targets, vec![Known::Known(Target::Simulated)]);
}

pub fn request<T: Body>(script: &str, method: c::Method) -> T {
    let message = script.lines().filter_map(|line| line.strip_prefix("> "))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .find(|message| matches!(&message.kind, hbs_rpc::MessageKind::Request { method: name, .. } if name == method.as_str())).unwrap();
    T::decode(message.field("params").unwrap()).unwrap().value
}

pub fn started(control: &mut EngineControl) -> Started {
    match block_on(control.start(request(BOOT, c::Method::Start))).unwrap() {
        StartOutcome::Started(value) => value,
        other => panic!("{other:?}"),
    }
}

pub fn event(events: &mut ControlEvents) -> ClientEvent {
    block_on(events.next_event()).unwrap().unwrap()
}

pub fn ended(events: &mut ControlEvents) -> EngineEnd {
    let end = match event(events) {
        ClientEvent::Ended(end) => end,
        other => panic!("{other:?}"),
    };
    assert_eq!(block_on(events.next_event()), Ok(None));
    assert_eq!(block_on(events.next_event()), Ok(None));
    end
}

pub fn journal(executable: &std::path::Path) -> String {
    std::fs::read_to_string(peer::journal_path(executable)).unwrap()
}

pub fn sent(script: &str) -> Vec<String> {
    script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(str::to_owned)
        .collect()
}

pub fn check_journal(executable: &std::path::Path, script: &str) {
    let raw = journal(executable);
    let mut lines = raw.lines();
    assert_eq!(lines.next(), Some("# arg engine"));
    let lines: Vec<_> = lines
        .map(|line| c::mask_transcript_line(line).unwrap())
        .collect();
    assert_eq!(lines, sent(script));
}

pub fn head(script: &str, lines: usize) -> String {
    script
        .lines()
        .take(lines)
        .map(|line| format!("{line}\n"))
        .collect()
}
