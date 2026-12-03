//! FX-ASK3, the run model's share of what FX-ASK2's review left (`packages/FX-ASK2/review.md`).
//!
//! - F1 and C2, over the replay peer of the hand transcript
//!   `fixtures/s9/operator/bench-person.transcript`: a bench run whose engine ends an asking at its
//!   limit by itself, refuses the model's `timeout` that came after that end, and refuses the
//!   person's answer that came after the limit as late. Neither refusal is an error, and the
//!   line's end (`timeout`) stands.
//! - F4 (a) and (b), over the hand scripts `refused-answer.peer` and `late-refusal.peer`: an answer
//!   the engine refused while it still asks lets the question take an answer again and keeps its
//!   limit; a limit reached while the refused answer was on its way sends `timeout` then.
//!
//! Each masked journal must equal its script's request lines.
use super::support;
use futures::StreamExt;
use gpui::{AppContext, Entity, TestAppContext};
use hbs_engine_client::{EngineControl, PeerInfo, launch};
use hbs_runs::*;
use hbs_schema::Digest;
use hbs_testkit::{Limits, Role, supervise};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const BENCH: &str = include_str!("../../../../fixtures/s9/operator/bench-person.transcript");
const REFUSED: &str = include_str!("refused-answer.peer");
const LATE: &str = include_str!("late-refusal.peer");
const GENERATION: u64 = 1;
/// The supervised case's limit: a test constant, not a product timeout.
const CASE: Duration = Duration::from_secs(90);
/// The bound of a wait for a line the peer received: longer than the case, so that a line that
/// never comes is ended by the supervisor at the case limit and no wait of the test decides by
/// the clock.
const PAST_THE_CASE: Duration = Duration::from_secs(2 * CASE.as_secs());

fn supervised(name: &str) -> bool {
    supervise(
        name,
        Limits {
            case: CASE,
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
}

/// The scripts' run: its test file, profile and run digest by hand, on `target`.
fn request(scratch: &Path, target: RunTarget) -> RunRequest {
    let digest = |fill: &str| {
        Digest::new(&format!("sha256:{}", fill.repeat(64)))
            .unwrap_or_else(|| panic!("invalid hand digest {fill}"))
    };
    let file = RunInputFile {
        path: scratch.join("answered.hbt").into(),
        digest: digest("a"),
    };
    let profile = RunInputFile {
        path: scratch.join("board_a.dut.toml").into(),
        digest: digest("c"),
    };
    RunRequest {
        target,
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest("b"),
        out: scratch.into(),
    }
}

/// The replay peer of `script` after its handshake, a run model fed by its events, and the run.
struct Replay {
    executable: PathBuf,
    handle: Rc<RefCell<EngineControl>>,
    exit: hbs_engine_client::Reply<Option<i64>>,
    pump: gpui::Task<()>,
    service: Entity<Runs>,
    events: futures::channel::mpsc::UnboundedReceiver<RunsEvent>,
    id: RunId,
}

async fn replay(
    cx: &mut TestAppContext,
    name: &str,
    script: &str,
    target: RunTarget,
) -> (Replay, PathBuf) {
    cx.executor().allow_parking();
    let scratch = hbs_testkit::scratch_dir(name);
    let executable = support::replay(&scratch, script);
    let (mut control, mut events) = launch(&executable)
        .await
        .unwrap_or_else(|error| panic!("{error:?}"));
    let peer = PeerInfo {
        name: "hbstudio".into(),
        version: "test".into(),
    };
    let shaken = match target {
        RunTarget::Bench { .. } => control.handshake_bench(peer),
        RunTarget::Simulated => control.handshake(peer),
    };
    shaken.await.unwrap_or_else(|error| panic!("{error:?}"));
    let exit = control.process_exit();
    let handle = Rc::new(RefCell::new(control));
    let service = cx.new(Runs::new);
    let snapshots = cx.events(&service);
    let receiving = service.clone();
    let pump = cx.spawn(move |mut app| async move {
        while let Some(event) = events
            .next_event()
            .await
            .unwrap_or_else(|error| panic!("{error:?}"))
        {
            receiving
                .update(&mut app, |s, cx| s.receive(GENERATION, &event, cx))
                .unwrap_or_else(|error| panic!("{error:?}"));
        }
    });
    let id = service
        .update(cx, |s, cx| {
            s.start(
                support::session(GENERATION),
                handle.clone(),
                request(&scratch, target),
                cx,
            )
        })
        .unwrap_or_else(|error| panic!("{error:?}"));
    (
        Replay {
            executable,
            handle,
            exit,
            pump,
            service,
            events: snapshots,
            id,
        },
        scratch,
    )
}

/// What the model published: each run view and each control error, in order.
#[derive(Debug)]
enum Seen {
    Run(Arc<RunView>),
    Error(String),
}

impl Replay {
    /// The events until a run view that `ready` accepts, that one last.
    async fn until(&mut self, what: &str, ready: impl Fn(&RunView) -> bool) -> Vec<Seen> {
        let mut seen = Vec::new();
        loop {
            match self
                .events
                .next()
                .await
                .unwrap_or_else(|| panic!("run events ended before {what}"))
            {
                RunsEvent::Changed(snapshot) => {
                    if let Some(run) = snapshot.current.clone() {
                        let done = ready(&run);
                        seen.push(Seen::Run(run));
                        if done {
                            return seen;
                        }
                    }
                }
                RunsEvent::ControlError { detail, .. } => {
                    seen.push(Seen::Error(detail.english));
                }
                _ => {}
            }
        }
    }

    /// The events until a control error, that one last.
    async fn until_error(&mut self, what: &str) -> Vec<Seen> {
        let mut seen = Vec::new();
        loop {
            match self
                .events
                .next()
                .await
                .unwrap_or_else(|| panic!("run events ended before {what}"))
            {
                RunsEvent::Changed(snapshot) => {
                    if let Some(run) = snapshot.current.clone() {
                        seen.push(Seen::Run(run));
                    }
                }
                RunsEvent::ControlError { detail, .. } => {
                    seen.push(Seen::Error(detail.english));
                    return seen;
                }
                _ => {}
            }
        }
    }

    /// The events published so far, without waiting.
    fn drained(&mut self) -> Vec<Seen> {
        let mut seen = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            match event {
                RunsEvent::Changed(snapshot) => {
                    if let Some(run) = snapshot.current.clone() {
                        seen.push(Seen::Run(run));
                    }
                }
                RunsEvent::ControlError { detail, .. } => seen.push(Seen::Error(detail.english)),
                _ => {}
            }
        }
        seen
    }

    fn current(&self, cx: &TestAppContext) -> Arc<RunView> {
        self.service
            .read_with(cx, |s, _| s.snapshot().current.clone())
            .unwrap_or_else(|| panic!("no current run"))
    }

    fn answer(&self, cx: &mut TestAppContext, token: u64, answer: PersonReply) {
        let id = self.id;
        self.service
            .update(cx, |s, cx| s.answer_person(id, token, answer, cx))
            .unwrap_or_else(|error| panic!("answer {answer:?} to {token}: {error:?}"));
    }

    /// Ends the session; the masked journal must equal the script's request lines.
    async fn close(self, script: &str, scratch: PathBuf) {
        let shutdown = self.handle.borrow_mut().shutdown();
        shutdown.await.unwrap_or_else(|error| panic!("{error:?}"));
        self.handle.borrow().close();
        self.pump.await;
        assert_eq!(
            self.exit.await.unwrap_or_else(|error| panic!("{error:?}")),
            Some(0)
        );
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&self.executable))
            .unwrap_or_else(|error| panic!("{error:?}"));
        let sent = journal
            .lines()
            .skip(1)
            .map(|line| {
                hbs_wire::control::mask_transcript_line(line)
                    .unwrap_or_else(|error| panic!("{error:?}"))
            })
            .collect::<Vec<_>>();
        let expected = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>();
        assert_eq!(sent, expected);
        fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
    }
}

fn asked(run: &RunView, token: u64) -> bool {
    run.person.as_ref().is_some_and(|p| p.asked.token == token)
}

fn errors(seen: &[Seen]) -> Vec<&str> {
    seen.iter()
        .filter_map(|s| match s {
            Seen::Error(text) => Some(text.as_str()),
            Seen::Run(_) => None,
        })
        .collect()
}

/// The token and answer of the line's end each run view held, in order.
fn ends(seen: &[Seen]) -> Vec<Option<(u64, Known<PersonReply>)>> {
    seen.iter()
        .filter_map(|s| match s {
            Seen::Run(run) => Some(
                run.person_end
                    .as_ref()
                    .map(|end| (end.asked.token, end.answer.clone())),
            ),
            Seen::Error(_) => None,
        })
        .collect()
}

/// F1 and C2, the model's share (acceptance 2). The engine of a bench run ends the first asking
/// at its limit by itself and refuses the model's own `timeout` that came after that end: no
/// control error, and the line's end stands as `timeout` once the question went. The person's
/// `확인` to the second asking comes after its limit: refused as late, no control error, and the
/// end is `timeout`, not the answer. The run's end takes the end away. The slips: a control
/// error for the engine's own end of an asking (the notice on the run panel), the end's answer
/// dropped (nothing says how the line ended), a late answer shown as taken.
#[gpui::test]
async fn a_bench_asking_the_engine_ended_is_no_error_and_its_end_stands(cx: &mut TestAppContext) {
    if supervised("runs::fx_ask3::a_bench_asking_the_engine_ended_is_no_error_and_its_end_stands") {
        return;
    }
    let (mut run, scratch) = replay(
        cx,
        "runs-fx-ask3-bench",
        BENCH,
        RunTarget::Bench { session: 7 },
    )
    .await;
    let seen = run.until("the first asking", |r| asked(r, 1)).await;
    assert_eq!(errors(&seen), Vec::<&str>::new());
    let wait = run
        .current(cx)
        .person
        .clone()
        .unwrap_or_else(|| panic!("no question"));
    // The engine's clock is real: what is left when it asked is measured from the model's
    // receipt, on the model's clock.
    let deadline = wait.deadline.unwrap_or_else(|| panic!("no deadline"));
    assert_eq!(deadline - wait.received, Duration::from_secs(2));
    let left = deadline.saturating_duration_since(cx.executor().now());
    cx.executor().advance_clock(left);
    let seen = run.until("the second asking", |r| asked(r, 2)).await;
    assert_eq!(errors(&seen), Vec::<&str>::new(), "{seen:?}");
    let timeout = Some((1, Known::Known(PersonReply::Timeout)));
    assert!(
        seen.iter().any(|s| matches!(s, Seen::Run(r)
            if r.person.is_none() && r.person_end.as_ref().map(|e| (e.asked.token, e.answer.clone())) == timeout)),
        "the first line's end did not stand: {seen:?}"
    );
    // The next asking takes the end away.
    assert_eq!(run.current(cx).person_end, None);
    run.answer(cx, 2, PersonReply::Confirmed);
    let seen = run
        .until("the end of the second asking", |r| r.person.is_none())
        .await;
    assert_eq!(errors(&seen), Vec::<&str>::new(), "{seen:?}");
    // The view the asking's end made: the line's end is the engine's `timeout`, not `확인`.
    assert_eq!(
        ends(&seen).last().cloned().flatten(),
        Some((2, Known::Known(PersonReply::Timeout))),
        "{seen:?}"
    );
    let seen = run
        .until("the run's end", |r| r.phase == Phase::Ended)
        .await;
    assert_eq!(errors(&seen), Vec::<&str>::new(), "{seen:?}");
    assert!(
        ends(&seen)
            .iter()
            .all(|end| end.as_ref().is_none_or(|(token, _)| *token == 2)),
        "{seen:?}"
    );
    let ended = run.current(cx);
    assert_eq!(
        (ended.person.clone(), ended.person_end.clone()),
        (None, None)
    );
    run.close(BENCH, scratch).await;
}

/// F3: a wait whose end the model's clock cannot hold has no deadline (the model then measures
/// no limit and says why), and one it can hold ends where the wait does. The slips: the instant
/// of receipt made the deadline (the panel's `0초` and a `timeout` at once), a deadline moved off
/// the wait's length.
#[test]
fn a_deadline_the_clock_cannot_hold_is_none_and_no_other_instant() {
    let received = std::time::Instant::now();
    assert_eq!(person_deadline(received, Duration::MAX), None);
    let minute = Duration::from_secs(60);
    assert_eq!(
        person_deadline(received, minute).map(|deadline| deadline - received),
        Some(minute)
    );
}

/// F4 (a). The engine refuses the person's answer and still asks: the model says the refusal
/// (`person_answer_refused`), the question takes an answer again at once, and the next answer
/// goes. The second asking's answer is refused too and no answer follows: at the limit on the
/// model's clock the model answers `timeout`. The slips: the refused answer left as the one on
/// its way (the answers stay off as `쓸 수 없음(엔진 응답 대기)`, the second answer is refused by
/// the model, and no `timeout` ever goes: the run waits on a person for good).
#[gpui::test]
async fn a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit(
    cx: &mut TestAppContext,
) {
    if supervised(
        "runs::fx_ask3::a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit",
    ) {
        return;
    }
    let (mut run, scratch) =
        replay(cx, "runs-fx-ask3-refused", REFUSED, RunTarget::Simulated).await;
    run.until("the first asking", |r| asked(r, 1)).await;
    run.answer(cx, 1, PersonReply::Yes);
    let refused = run.until_error("the refusal").await;
    assert_eq!(errors(&refused).len(), 1, "{refused:?}");
    assert!(
        errors(&refused)[0].contains("person_answer_refused"),
        "{refused:?}"
    );
    // The refusal's turn is over: the question is the engine's still and takes an answer again.
    let now = run.current(cx);
    assert_eq!(
        now.person.as_ref().map(|p| (p.asked.token, p.answering)),
        Some((1, None))
    );
    run.answer(cx, 1, PersonReply::No);
    run.until("the first asking's end", |r| r.person.is_none())
        .await;
    run.until("the second asking", |r| asked(r, 2)).await;
    run.answer(cx, 2, PersonReply::Confirmed);
    run.until_error("the second refusal").await;
    let now = run.current(cx);
    assert_eq!(
        now.person.as_ref().map(|p| (p.asked.token, p.answering)),
        Some((2, None))
    );
    // No answer follows: at the limit the model answers `timeout`.
    let wait = now.person.clone().unwrap_or_else(|| panic!("no question"));
    let deadline = wait.deadline.unwrap_or_else(|| panic!("no deadline"));
    cx.executor()
        .advance_clock(deadline.saturating_duration_since(cx.executor().now()));
    cx.run_until_parked();
    let sent = run.drained();
    assert!(
        sent.iter().any(|s| matches!(s, Seen::Run(r)
            if r.person.as_ref().is_some_and(|p| p.asked.token == 2 && p.answering == Some(PersonReply::Timeout)))),
        "no timeout at the limit: {sent:?}"
    );
    assert_eq!(errors(&sent), Vec::<&str>::new());
    run.until("the run's end", |r| r.phase == Phase::Ended)
        .await;
    run.close(REFUSED, scratch).await;
}

/// F4 (b). The refusal of the person's answer reaches the model only after its clock reached the
/// limit: the timer found the answer on its way and sent nothing; the refusal sends `timeout`
/// then, in the same turn. The slips: the limit lost behind the refused answer (no `timeout`
/// goes: the run waits on a person for good), a `timeout` sent while the answer was on its way
/// (two answers at once).
#[gpui::test]
async fn a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout(
    cx: &mut TestAppContext,
) {
    if supervised(
        "runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout",
    ) {
        return;
    }
    let (mut run, scratch) = replay(cx, "runs-fx-ask3-late", LATE, RunTarget::Simulated).await;
    run.until("the asking", |r| asked(r, 1)).await;
    run.answer(cx, 1, PersonReply::Yes);
    let wait = run
        .current(cx)
        .person
        .clone()
        .unwrap_or_else(|| panic!("no question"));
    assert_eq!(wait.answering, Some(PersonReply::Yes));
    // The model has queued the answer. Let the peer receive it before the
    // higher-priority heartbeat releases the refusal from the hand script: the event is the
    // answer's line in the peer's journal (the heartbeat goes on a lane ahead of the answer's,
    // so sending it before this line would reorder the script).
    let yes_request = LATE
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .nth(2)
        .expect("the answer after initialize and start");
    hbs_testkit::wait_for_journal_line(
        &hbs_testkit::peer::journal_path(&run.executable),
        PAST_THE_CASE,
        |line| hbs_wire::control::mask_transcript_line(line).is_ok_and(|sent| sent == yes_request),
    )
    .expect("the peer received the pending answer");
    let deadline = wait.deadline.unwrap_or_else(|| panic!("no deadline"));
    cx.executor()
        .advance_clock(deadline.saturating_duration_since(cx.executor().now()));
    cx.run_until_parked();
    // The limit came while the answer was on its way: nothing more went.
    let now = run.current(cx);
    assert_eq!(
        now.person.as_ref().map(|p| (p.asked.token, p.answering)),
        Some((1, Some(PersonReply::Yes)))
    );
    assert_eq!(errors(&run.drained()), Vec::<&str>::new());
    // The heartbeat lets the engine's refusal out.
    let beat = run.handle.borrow().heartbeat();
    beat.await.unwrap_or_else(|error| panic!("{error:?}"));
    let refused = run.until_error("the refusal").await;
    assert!(
        errors(&refused)[0].contains("person_answer_refused"),
        "{refused:?}"
    );
    // The refusal's turn: said, then `timeout` sent at once.
    let turn = run.drained();
    assert!(
        turn.iter().any(|s| matches!(s, Seen::Run(r)
            if r.person.as_ref().is_some_and(|p| p.answering == Some(PersonReply::Timeout)))),
        "no timeout after the late refusal: {turn:?}"
    );
    run.until("the run's end", |r| r.phase == Phase::Ended)
        .await;
    run.close(LATE, scratch).await;
}
