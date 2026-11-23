#![cfg(test)]

use hbs_link::{
    AdapterAdmission, ControlRequest, EndpointHost, EndpointLaunch, EndpointRole, LinkErrorKind,
    LinkEvent, session::Answer,
};
use hbs_schema::{Detail, Name, TypeName};
use hbs_testkit::{Limits, Role, TestSignal, supervise};
use hbs_wire::device;
use std::{
    ffi::OsString,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    time::Duration,
};

const LIMIT: Duration = Duration::from_secs(20);
const CONTROL: &str = include_str!("../../../../fixtures/s3/link/control.transcript");
const SILENT: &str = include_str!("../../../../fixtures/s3/link/silent.transcript");
const EXIT: &str = include_str!("../../../../fixtures/s3/link/exit.transcript");
const CHILD: &str = "hbs-link child ";

fn name(value: &str) -> Name {
    Name::new(value).unwrap()
}
fn supervised(test: &str) -> bool {
    supervise(
        test,
        Limits {
            case: Duration::from_secs(90),
            reap: LIMIT,
        },
    ) == Role::Supervisor
}

fn driver(admission: AdapterAdmission) -> EndpointRole {
    EndpointRole::Driver {
        pack: TypeName::new("example").unwrap(),
        driver: TypeName::new("relay").unwrap(),
        admission,
    }
}

fn missing(role: EndpointRole, endpoint: &str) -> EndpointLaunch {
    EndpointLaunch {
        name: name(endpoint),
        executable: PathBuf::from("missing.exe"),
        args: Vec::new(),
        pack_dir: PathBuf::from("missing-pack"),
        environment: Vec::new(),
        role,
    }
}

#[test]
fn admission_is_refused_before_an_executable_or_directory_is_touched() {
    let mut host = EndpointHost::new();
    assert_eq!(
        host.launch(missing(driver(AdapterAdmission::ProductUnverified), "bad"))
            .unwrap_err()
            .kind,
        LinkErrorKind::ProductUnverified
    );
    let error = host
        .launch(missing(
            driver(AdapterAdmission::NotAllowed(Detail {
                kind: "digest_changed".to_owned(),
                text: Some("EXAMPLE0001".to_owned()),
            })),
            "bad",
        ))
        .unwrap_err();
    assert_eq!(error.kind, LinkErrorKind::NotAllowed);
    assert!(error.detail.contains("digest_changed") && error.detail.contains("EXAMPLE0001"));
}

#[cfg(feature = "fixtures")]
#[test]
fn practice_has_the_same_admission_and_seventeenth_endpoint_boundary() {
    use hbs_link::fixtures::{PracticeEndpoint, practice};
    let error = practice(vec![(
        name("denied"),
        PracticeEndpoint::Memory,
        driver(AdapterAdmission::ProductUnverified),
    )])
    .unwrap_err();
    assert_eq!(error.kind, LinkErrorKind::ProductUnverified);
    let endpoints = (0..16)
        .map(|index| {
            (
                name(&format!("peer{index}")),
                PracticeEndpoint::Memory,
                EndpointRole::Simulator,
            )
        })
        .collect();
    let mut host = practice(endpoints).unwrap();
    assert_eq!(
        host.launch(missing(EndpointRole::Simulator, "extra"))
            .unwrap_err()
            .kind,
        LinkErrorKind::EndpointLimit
    );
    let endpoints = vec![
        (
            name("same"),
            PracticeEndpoint::Memory,
            EndpointRole::Simulator
        );
        2
    ];
    assert_eq!(
        practice(endpoints).unwrap_err().kind,
        LinkErrorKind::DuplicateEndpoint
    );
}

fn peer(folder: &Path, file: &str, script: &str, endpoint: &str) -> EndpointLaunch {
    let current = std::env::current_exe().unwrap();
    let built = current
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    assert!(
        built.is_file(),
        "build hbs_testkit before this process test"
    );
    let executable = folder.join(file);
    fs::copy(built, &executable).unwrap();
    fs::write(
        hbs_testkit::peer::script_path(&executable),
        script.as_bytes(),
    )
    .unwrap();
    EndpointLaunch {
        name: name(endpoint),
        executable,
        args: Vec::new(),
        pack_dir: folder.to_path_buf(),
        environment: Vec::new(),
        role: EndpointRole::Simulator,
    }
}

fn reply(host: &mut EndpointHost, endpoint: &str, ticket: hbs_link::Ticket) -> hbs_rpc::Message {
    loop {
        match host
            .next(LIMIT)
            .unwrap()
            .expect("reply before the bounded wait")
        {
            LinkEvent::Diagnostic { .. } => {}
            LinkEvent::Answer {
                endpoint: from,
                ticket: received,
                answer: Answer::Reply(message),
                call: None,
            } => {
                assert_eq!(from, name(endpoint));
                assert_eq!(received, ticket);
                return message;
            }
            event => panic!("unexpected {event:?}"),
        }
    }
}

#[test]
fn a_silent_endpoint_does_not_block_control_and_every_frame_is_sent_once() {
    if supervised("hosting::a_silent_endpoint_does_not_block_control_and_every_frame_is_sent_once")
    {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let good = peer(&folder, "good.exe", CONTROL, "good");
    let journal = hbs_testkit::peer::journal_path(&good.executable);
    let mut host = EndpointHost::new();
    host.launch(peer(&folder, "silent.exe", SILENT, "silent"))
        .unwrap();
    host.launch(good).unwrap();
    host.control(&name("silent"), ControlRequest::Shutdown)
        .unwrap();
    assert!(
        host.control(
            &name("good"),
            ControlRequest::Cancel(device::Cancel {
                call: "c7".to_owned()
            })
        )
        .unwrap()
        .is_none()
    );
    assert!(
        host.control(
            &name("good"),
            ControlRequest::Kick(device::Kick {
                device: "dev-main".to_owned()
            })
        )
        .unwrap()
        .is_none()
    );
    let health = host
        .control(
            &name("good"),
            ControlRequest::Health(device::Health {
                device: "dev-main".to_owned(),
            }),
        )
        .unwrap()
        .unwrap();
    let healthy = reply(&mut host, "good", health);
    assert_eq!(hbs_link::reply::health(&healthy).1, Some(true));
    let safe = host
        .control(
            &name("good"),
            ControlRequest::Safe(device::Safe {
                device: "dev-main".to_owned(),
                deadline_ms: 5000,
            }),
        )
        .unwrap()
        .unwrap();
    reply(&mut host, "good", safe);
    let shutdown = host
        .control(&name("good"), ControlRequest::Shutdown)
        .unwrap()
        .unwrap();
    reply(&mut host, "good", shutdown);
    let received = fs::read_to_string(journal).unwrap();
    let lines: Vec<&str> = received.lines().collect();
    let expected: Vec<&str> = CONTROL
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    assert_eq!(lines.len(), expected.len());
    // Notifications can be reordered by their independently reserved priority lanes.
    let mut notifications = lines[..2].to_vec();
    notifications.sort();
    let mut expected_notifications = expected[..2].to_vec();
    expected_notifications.sort();
    assert_eq!(notifications, expected_notifications);
    assert_eq!(&lines[2..], &expected[2..]);
}

#[test]
fn child_entry() {
    let args: Vec<String> = std::env::args().collect();
    let Some(markers) = args
        .iter()
        .find_map(|argument| argument.strip_prefix(CHILD))
    else {
        return;
    };
    let signals: Vec<TestSignal> = markers
        .split('|')
        .map(|name| TestSignal::open(name).unwrap())
        .collect();
    assert_eq!(signals.len(), 4);
    let context = std::env::current_dir().unwrap().join("context.txt");
    let mut environment: Vec<_> = std::env::vars().collect();
    environment.sort();
    let text = format!("args={args:?}\nenvironment={environment:?}\n");
    fs::write(context, text.as_bytes()).unwrap();
    signals[0].set().unwrap();
    let mut stdin = Vec::new();
    io::stdin().read_to_end(&mut stdin).unwrap();
    signals[1].set().unwrap();
    assert!(signals[2].wait(LIMIT).unwrap());
    signals[3].set().unwrap();
}

#[test]
fn argv_cwd_explicit_environment_and_drop_eof_use_the_common_host() {
    if supervised("hosting::argv_cwd_explicit_environment_and_drop_eof_use_the_common_host") {
        return;
    }
    let signals: Vec<TestSignal> = (0..4).map(|_| TestSignal::new().unwrap()).collect();
    assert!(!signals[0].wait(Duration::ZERO).unwrap());
    let markers = signals
        .iter()
        .map(TestSignal::name)
        .collect::<Vec<_>>()
        .join("|");
    let payload = "한글 공백 % & | ^ ! < > ; = 🦀";
    let folder = std::env::current_dir().unwrap().join("pack space");
    fs::create_dir(&folder).unwrap();
    let args = [
        "--exact",
        "hosting::child_entry",
        "--nocapture",
        "--quiet",
        "--skip",
        &format!("{CHILD}{markers}"),
        "--skip",
        payload,
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    let mut host = EndpointHost::new();
    host.launch(EndpointLaunch {
        name: name("child"),
        executable: std::env::current_exe().unwrap(),
        args,
        pack_dir: folder.clone(),
        environment: vec![(
            OsString::from("LINK_FIXTURE"),
            OsString::from("EXAMPLE0001"),
        )],
        role: EndpointRole::Simulator,
    })
    .unwrap();
    assert!(signals[0].wait(LIMIT).unwrap());
    let context = fs::read_to_string(folder.join("context.txt")).unwrap();
    assert!(context.contains(payload), "{context}");
    assert!(
        context.contains("environment=[(\"LINK_FIXTURE\", \"EXAMPLE0001\")]"),
        "{context}"
    );
    drop(host);
    assert!(
        signals[1].wait(LIMIT).unwrap(),
        "dropping the host did not deliver EOF"
    );
    assert!(!signals[3].wait(Duration::ZERO).unwrap());
    signals[2].set().unwrap();
    assert!(
        signals[3].wait(LIMIT).unwrap(),
        "SafeOnEof killed the child before it finished its EOF work"
    );
}

#[cfg(feature = "fixtures")]
#[test]
fn a_credit_on_closed_input_preserves_the_actual_stdout_end_reason() {
    if supervised("hosting::a_credit_on_closed_input_preserves_the_actual_stdout_end_reason") {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let mut host = EndpointHost::new();
    host.launch(peer(&folder, "ended.exe", EXIT, "ended"))
        .unwrap();
    let mut ended = host.termination(&name("ended")).unwrap();
    assert_eq!(
        hbs_rpc::wait_until(&mut ended, LIMIT).unwrap(),
        hbs_rpc::EndReason::StdoutClosed
    );
    let error = host
        .control(
            &name("ended"),
            ControlRequest::Credit(device::Credit {
                subscription: "u1".to_owned(),
                credit: 1,
            }),
        )
        .unwrap_err();
    assert_eq!(error.kind, LinkErrorKind::Closed);
    let Some(LinkEvent::Lost {
        endpoint,
        failure,
        detail,
    }) = host.next(LIMIT).unwrap()
    else {
        panic!("no closed reason");
    };
    assert_eq!(endpoint, name("ended"));
    assert_eq!(failure, hbs_engine::ConnectionFailure::Closed);
    assert_eq!(detail.kind, "stdout_closed");
}

/// A peer that leaves its pipe open without reading fills the outbound Flow lane.
/// The refusal reaches the endpoint ladder even though the process is still alive.
#[cfg(feature = "fixtures")]
#[test]
fn credit_on_a_stalled_live_pipe_is_queue_full_and_not_closed() {
    if supervised("hosting::credit_on_a_stalled_live_pipe_is_queue_full_and_not_closed") {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let endpoint = name("stalled");
    let mut host = EndpointHost::new();
    host.launch(peer(
        &folder,
        "stalled.exe",
        "hbs-transcript 1 stalled sender\n! stall\n",
        endpoint.as_str(),
    ))
    .unwrap();
    let stamp = host.process_stamp(&endpoint).unwrap();
    let subscription = "u".repeat(16 * 1024);
    let refused = (0..1024)
        .find_map(|_| {
            host.control(
                &endpoint,
                ControlRequest::Credit(device::Credit {
                    subscription: subscription.clone(),
                    credit: hbs_link::STREAM_CREDIT,
                }),
            )
            .err()
        })
        .expect("a live unread pipe must eventually fill its Flow lane");
    assert_eq!(refused.kind, LinkErrorKind::QueueFull, "{refused:?}");
    assert_eq!(
        futures::executor::block_on(hbs_rpc::recorded_life(stamp)).unwrap(),
        hbs_rpc::RecordedLife::Alive
    );
    let Some(LinkEvent::Lost {
        endpoint: lost,
        failure,
        detail,
    }) = host.next(LIMIT).unwrap()
    else {
        panic!("missing live lane refusal");
    };
    assert_eq!(lost, endpoint);
    assert_eq!(failure, hbs_engine::ConnectionFailure::Unresponsive);
    assert_eq!(detail.kind, "transport");
    assert!(detail.text.unwrap().contains("QueueFull"));
    host.safety(hbs_engine::SafetyEffect::EndAdapter {
        connection: endpoint,
    })
    .unwrap();
    loop {
        if let Some(LinkEvent::Device {
            input: hbs_engine::Input::Safety(input),
            ..
        }) = host.next(LIMIT).unwrap()
        {
            assert!(matches!(
                *input,
                hbs_engine::SafetyInput::AdapterEnded {
                    outcome: hbs_engine::ExchangeOutcome::Done,
                    ..
                }
            ));
            break;
        }
    }
}
