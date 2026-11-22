// Small, process-free public contract examples for downstream callers.
// LN-3: test assertions may panic.
#![allow(clippy::unwrap_used)]
use futures::{channel::oneshot, executor::block_on};
use hbs_rpc::*;
use std::{
    future::Future,
    pin::Pin,
    sync::mpsc,
    task::{Context, Poll},
    time::Duration,
};

#[test]
fn termination_signal_is_an_independent_cloneable_send_future() {
    fn signal<T: Clone + Send + 'static + std::future::Future<Output = EndReason>>() {}
    signal::<TerminationSignal>();
}

#[test]
fn device_surface_keeps_the_contract_signatures_and_send_order() {
    // Contracts 20 and 29a: a signature change is a contract change, so it
    // fails to compile here. Lane's variant order is the send order (Urgent,
    // then Flow, then Normal).
    fn launches<F: Future<Output = Result<(Connection, Events), Error>>>(
        _: impl FnOnce(LaunchSpec, DevicePolicy) -> F,
    ) {
    }
    launches(connect_device);
    let _: fn(&mut Connection, Lane, &str, Option<&RawValue>) -> Result<PendingResponse, Error> =
        Connection::request_in;
    let _: fn(&Connection, Lane, &str, Option<&RawValue>) -> Result<Receipt, Error> =
        Connection::notify_in;
    let _: fn(&Connection, Duration) -> Reaped = Connection::reap_within;
    let _: fn(&Connection) -> DropCount = Connection::dropped;
    let _: fn(DevicePolicy) -> Result<(Server, Events), Error> = serve_stdio;
    let _: fn(&Server, &Id, Outcome<'_>) -> Result<Receipt, Error> = Server::respond;
    let _: fn(&Server, &str, Option<&RawValue>) -> Result<Receipt, Error> = Server::notify;
    let _: fn(&Server) = Server::close_output;
    let _: fn(&Server) -> Option<EndReason> = Server::end_reason;
    let _: fn(&Server) -> TerminationSignal = Server::termination;
    // The caller's table: this crate knows no method name. A reserve of
    // zero is the receive rule of contract 20 (contract 31).
    let policy = DevicePolicy {
        classify,
        reserve: 0,
    };
    let note = Message::parse(br#"{"jsonrpc":"2.0","method":"note"}"#).unwrap();
    assert_eq!((policy.classify)(&note), Intake::Lossy);
    assert!(Lane::Urgent < Lane::Flow && Lane::Flow < Lane::Normal);
    // Contract 29a: the flow lane's send slots are a public code constant;
    // a host checks its stream budget against it at compile time.
    assert_eq!(FLOW_SEND_SLOTS, 8);
    assert_eq!(
        DropCount::default(),
        DropCount {
            messages: 0,
            faults: 0,
            overflowed: false
        }
    );
}

/// The caller's table of these tests: this crate knows no method name.
fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { .. } => Intake::Lossy,
        _ => Intake::Normal,
    }
}

#[test]
fn contract_31_surface_keeps_its_signatures_and_the_kick_lane_s_place() {
    // Contract 31 and unit 33a: a signature change is a contract change, so
    // it fails to compile here. The send order is the design's queue order:
    // safe, kick, cancel and credit, invoke (Urgent, Kick, Flow, Normal).
    let _: fn() -> Containment = containment;
    let _: fn() -> Result<ProcessStamp, Error> = own_stamp;
    let _: fn(&Connection) -> Result<ProcessStamp, Error> = Connection::stamp;
    fn ends<F: Future<Output = Result<Recorded, Error>>>(_: impl FnOnce(ProcessStamp) -> F) {}
    ends(end_recorded);
    let _ = [Recorded::Ended, Recorded::NotThatProcess, Recorded::Gone];
    let _ = Termination::SafeOnEof;
    // The creation time is part of the identity: the same identifier with
    // another creation time is another process.
    let stamp = ProcessStamp { pid: 7, created: 9 };
    assert_ne!(
        stamp,
        ProcessStamp {
            pid: 7,
            created: 10
        }
    );
    assert!(Lane::Urgent < Lane::Kick && Lane::Kick < Lane::Flow && Lane::Flow < Lane::Normal);
    // The kick lane's send slots are a public code constant.
    assert_eq!(KICK_SEND_SLOTS, 8);
}

/// A launch every check refuses if it is made: a missing executable in a
/// missing folder. Another refusal comes before every launch step.
fn unlaunchable(termination: Termination) -> LaunchSpec {
    let missing = std::env::current_dir().unwrap().join("contract-31-missing");
    LaunchSpec {
        executable: missing.join("absent.exe"),
        args: Vec::new(),
        cwd: missing,
        environment: Environment::ExplicitOnly(Vec::new()),
        termination,
    }
}

#[test]
fn a_safe_on_eof_launch_is_the_stage_marker_before_any_launch_step() {
    // Contract 31 stage stub (S3-N1): every launching entry refuses
    // SafeOnEof before it checks the executable, so nothing is launched and
    // nothing is ended. The two other policies reach the checks.
    let run_refused = block_on(run(unlaunchable(Termination::SafeOnEof))).unwrap_err();
    assert_eq!(run_refused.error.kind, ErrorKind::NotInThisStage);
    assert_eq!(run_refused.observed, ObservedOutput::default());
    let device = DevicePolicy {
        classify,
        reserve: 0,
    };
    let refusals = [
        block_on(connect(unlaunchable(Termination::SafeOnEof))).err(),
        block_on(connect_device(unlaunchable(Termination::SafeOnEof), device)).err(),
    ];
    for refused in refusals {
        assert_eq!(
            refused.map(|error| (error.kind, error.operation)),
            Some((ErrorKind::NotInThisStage, "spawn".to_owned()))
        );
    }
    for termination in [Termination::Cooperative, Termination::OwnedTree] {
        let refused = block_on(connect(unlaunchable(termination))).err();
        assert_eq!(
            refused.map(|error| error.kind),
            Some(ErrorKind::MissingExecutable)
        );
    }
}

#[test]
fn a_device_reserve_is_refused_before_any_launch_step_and_zero_launches_as_before() {
    // Contract 31: a reserve not below EVENT_CAPACITY is refused for good;
    // any other reserve above zero is the stage stub (S3-N1). Both come
    // before the launch checks. A reserve of zero goes on to them.
    let launch = |reserve| {
        block_on(connect_device(
            unlaunchable(Termination::Cooperative),
            DevicePolicy { classify, reserve },
        ))
        .err()
        .map(|error| (error.kind, error.operation))
    };
    assert_eq!(
        launch(0),
        Some((
            ErrorKind::MissingExecutable,
            "validate executable".to_owned()
        ))
    );
    for (reserve, kind) in [
        (1, ErrorKind::NotInThisStage),
        (EVENT_CAPACITY - 1, ErrorKind::NotInThisStage),
        (EVENT_CAPACITY, ErrorKind::InvalidReserve),
        (usize::MAX, ErrorKind::InvalidReserve),
    ] {
        assert_eq!(launch(reserve), Some((kind, "connect_device".to_owned())));
    }
}

#[test]
fn the_job_check_and_this_process_s_stamp_are_the_stage_marker_not_an_unknown_answer() {
    // Contract 31 stage stub (S3-N1). An answer that could not be asked is
    // an `Err` with its OS reason; the stub is `NotInThisStage` in each of
    // the three answers and in this process's stamp, never a value.
    let check = containment();
    for answer in [&check.in_job, &check.kill_on_close, &check.breakaway] {
        assert_eq!(
            answer.as_ref().err().map(|error| error.kind),
            Some(ErrorKind::NotInThisStage)
        );
    }
    assert_eq!(
        own_stamp().err().map(|error| error.kind),
        Some(ErrorKind::NotInThisStage)
    );
}

#[test]
fn wait_until_returns_a_ready_result_even_with_a_zero_limit() {
    // The future is polled before the limit is looked at.
    assert_eq!(
        wait_until(&mut futures::future::ready(7), Duration::ZERO),
        Ok(7)
    );
}

#[test]
fn elapsed_wait_keeps_the_future_and_a_late_result_reaches_it() {
    // OD-38 / I7: Elapsed borrows, never cancels; the same future gets the
    // late result. The never-ready waits end by the limit, not by a result.
    let (send, mut receive) = oneshot::channel::<u32>();
    assert_eq!(wait_until(&mut receive, Duration::ZERO), Err(Elapsed));
    assert_eq!(
        wait_until(&mut receive, Duration::from_millis(1)),
        Err(Elapsed)
    );
    assert!(!send.is_canceled());
    send.send(5).unwrap();
    assert_eq!(wait_until(&mut receive, Duration::ZERO), Ok(Ok(5)));
}

/// Reports its first pending poll, so the other thread completes the inner
/// future only after `wait_until` registered its waker and is about to park.
struct FirstPoll {
    inner: oneshot::Receiver<u32>,
    polled: Option<mpsc::Sender<()>>,
}
impl Future for FirstPoll {
    type Output = Result<u32, oneshot::Canceled>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let result = Pin::new(&mut self.inner).poll(cx);
        if result.is_pending()
            && let Some(polled) = self.polled.take()
        {
            polled.send(()).unwrap();
        }
        result
    }
}

#[test]
fn a_wake_from_another_thread_ends_the_wait_before_the_limit() {
    // The waker wait_until gives the future must unpark the waiting thread.
    // A waker that does not would still return the value, but only after
    // sleeping out the whole limit (the poll after the park finds it), so
    // the limit is generous and the check is only that it did not pass.
    let limit = Duration::from_secs(60);
    let (send, inner) = oneshot::channel::<u32>();
    let (polled, first_poll) = mpsc::channel();
    let helper = std::thread::spawn(move || {
        first_poll.recv().unwrap();
        send.send(9).unwrap();
    });
    let mut future = FirstPoll {
        inner,
        polled: Some(polled),
    };
    let started = std::time::Instant::now();
    assert_eq!(wait_until(&mut future, limit), Ok(Ok(9)));
    assert!(started.elapsed() < limit);
    helper.join().unwrap();
}

#[test]
fn raw_message_is_the_lossless_extension_surface() {
    // AC10 / FB-2: preserve unknown fields, errors and exact JSON numbers.
    let text = r#"{ "jsonrpc": "2.0", "id": "fixture", "error": {"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}, "future-field": [null,true] }"#;
    let message = Message::parse(text.as_bytes()).unwrap();
    assert_eq!(message.raw(), text);
    assert_eq!(message.field("future-field").unwrap().get(), "[null,true]");
    assert_eq!(
        message.field("error").unwrap().get(),
        r#"{"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}"#
    );
    assert_eq!(
        message.kind,
        MessageKind::Response {
            id: Id::String("fixture".into()),
            is_error: true
        }
    );
}
