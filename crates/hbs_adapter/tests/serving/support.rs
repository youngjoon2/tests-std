use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, Environment, Event, Events, Intake, LaunchSpec, Message, PendingResponse,
    Termination,
};
use hbs_wire::{
    Known, RawJson,
    device::{self, Body, Method},
};
use std::{path::PathBuf, time::Duration};

pub(super) fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(
        name,
        hbs_testkit::Limits {
            case: Duration::from_secs(60),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
}
pub(super) fn raw(text: &str) -> RawJson {
    RawJson::new(hbs_rpc::RawValue::from_string(text.into()).unwrap())
}
pub(super) struct Evidence {
    journal: PathBuf,
    stderr: hbs_rpc::StderrCapture,
}
pub(super) fn launch(case: &str) -> (Connection, Events, Evidence) {
    let cwd = hbs_testkit::scratch_dir("adapter");
    let journal = cwd.join("journal.txt");
    let (mut connection, events, stderr) = block_on(hbs_rpc::connect_device_capturing_stderr(
        LaunchSpec {
            executable: PathBuf::from(env!("CARGO_BIN_EXE_hbs-adapter-rig")),
            args: vec![
                "--case".into(),
                case.into(),
                "--journal".into(),
                journal.clone().into_os_string(),
            ],
            cwd,
            environment: Environment::InheritAndOverride(Vec::new()),
            termination: Termination::SafeOnEof,
        },
        hbs_rpc::DevicePolicy {
            reserve: 4,
            classify: |_| Intake::Normal,
        },
    ))
    .unwrap();
    let initialized: device::Initialized = answer(
        &mut connection,
        Method::Initialize,
        &device::Initialize {
            protocol: 1,
            host: device::PeerInfo {
                name: "EXAMPLE_HOST".into(),
                version: "1".into(),
            },
            manifest_sha256: "a".repeat(64),
        },
    );
    assert_eq!(
        (initialized.eof_deadline_ms, initialized.latency_bound_ms),
        (Some(5000), Some(100))
    );
    (connection, events, Evidence { journal, stderr })
}
pub(super) fn pending(
    connection: &mut Connection,
    method: Method,
    body: &impl Body,
) -> PendingResponse {
    let body = body.encode().unwrap();
    connection
        .request_in(
            if method == Method::DeviceSafe {
                hbs_rpc::Lane::Urgent
            } else {
                hbs_rpc::Lane::Normal
            },
            method.as_str(),
            Some(&body),
        )
        .unwrap()
}
pub(super) fn answer<T: Body>(connection: &mut Connection, method: Method, body: &impl Body) -> T {
    result(block_on(pending(connection, method, body)).unwrap())
}
pub(super) fn result<T: Body>(message: Message) -> T {
    T::decode(
        message
            .field("result")
            .unwrap_or_else(|| panic!("reply: {}", message.raw())),
    )
    .unwrap()
    .value
}
pub(super) fn error(message: Message) -> device::ErrorObject {
    device::ErrorObject::decode(
        message
            .field("error")
            .unwrap_or_else(|| panic!("reply: {}", message.raw())),
    )
    .unwrap()
    .value
}
pub(super) fn notify(connection: &Connection, method: Method, body: &impl Body) {
    block_on(
        connection
            .notify_in(
                hbs_rpc::Lane::Flow,
                method.as_str(),
                Some(&body.encode().unwrap()),
            )
            .unwrap(),
    )
    .unwrap();
}
pub(super) fn open(connection: &mut Connection, id: &str, mode: device::OpenMode) {
    let opened: device::DeviceOpened = answer(
        connection,
        Method::DeviceOpen,
        &device::DeviceOpen {
            instance: id.into(),
            driver: "EXAMPLE_DRIVER".into(),
            address: "tunnel:EXAMPLE".into(),
            unit: None,
            settings: raw("{}"),
            target: None,
            mode: Known::Known(mode),
            deadline_ms: 3000,
        },
    );
    assert_eq!(opened.device, id);
}
pub(super) fn plan(connection: &mut Connection, id: &str, items: &[(&str, &str, u64, u64)]) {
    let stored: device::SafePlanStored = answer(
        connection,
        Method::DeviceSafePlan,
        &device::SafePlan {
            device: id.into(),
            revision: 1,
            plan: items
                .iter()
                .map(
                    |(channel, target, delay_ms, grace_ms)| device::SafePlanEntry {
                        endpoint: "supply".into(),
                        channel: (*channel).into(),
                        target: (*target).into(),
                        delay_ms: *delay_ms,
                        grace_ms: *grace_ms,
                        session_id: None,
                    },
                )
                .collect(),
        },
    );
    assert_eq!(stored.stored, 1);
}
pub(super) fn call(verb: &str, ms: u64) -> device::Invoke {
    device::Invoke {
        device: "EXAMPLE1".into(),
        endpoint: "supply".into(),
        call: "c1".into(),
        verb: verb.into(),
        channel: Some("a".into()),
        args: Vec::new(),
        deadline_ms: ms,
        artifact_dir: None,
    }
}
pub(super) fn entered(events: &mut Events) {
    loop {
        match block_on(events.next()).unwrap() {
            Event::Message(message) if matches!(&message.kind, hbs_rpc::MessageKind::Notification { method } if method == Method::Log.as_str()) =>
            {
                let log = device::Log::decode(message.field("params").unwrap())
                    .unwrap()
                    .value;
                if log.text == "invoke-entered c1" {
                    return;
                }
            }
            other => panic!("before callback entry: {other:?}"),
        }
    }
}
pub(super) fn finish(
    connection: Connection,
    mut events: Events,
    evidence: Evidence,
) -> (i64, String, String, Vec<Message>) {
    connection.close_stdin();
    let (exit, observed) = block_on(async {
        futures::join!(connection.wait(), async {
            let mut all = Vec::new();
            while let Some(event) = events.next().await {
                all.push(event);
            }
            all
        })
    });
    let bytes = block_on(evidence.stderr).unwrap();
    assert_eq!(connection.stderr_loss(), hbs_rpc::StderrLoss::default());
    let mut messages = Vec::new();
    for event in observed {
        match event {
            Event::Message(message) => messages.push(message),
            Event::Ended(_) => {}
            other => panic!("unexpected terminal event: {other:?}"),
        }
    }
    (
        exit.unwrap().code.unwrap(),
        std::fs::read_to_string(evidence.journal).unwrap(),
        String::from_utf8(bytes).unwrap(),
        messages,
    )
}
