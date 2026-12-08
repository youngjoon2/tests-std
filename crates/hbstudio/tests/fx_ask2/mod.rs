//! Package FX-ASK2 (ADR 0043, GEN-R-21) through the assembly. The real `hbs.exe` and
//! `hbs-sim.exe` run a simulation run of `fixtures/s9/operator/project/tests/answered.hbt` under
//! the bounded supervisor, in a project of the s1 profiles `board_a`. The engine asks the app's
//! person each person line; the run panel shows the question, and the person answers it with a
//! click of its button in the windowless window: [예] to the first `ask`, [확인] to the
//! `operator`, [아니요] to the second `ask`. The last `ask` is not answered: on the hand clock of
//! the test the app answers `timeout` at the engine's limit and not a millisecond before. The
//! record is the hand record of version 4 with those answers. Before the run, the plan replay of
//! the same file stands on the person lines.
//!
//! [`value_form`]: the command panel's keyword value form of the person lines (fix round 1).
mod value_form;

use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, Modifiers, TestAppContext};
use hbs_runs::{Phase, RunView, RunsEvent};
use hbs_workspace::NavTarget;
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::poll_fn,
    path::Path,
    rc::Rc,
    sync::Arc,
    task::{Poll, Waker},
    time::Duration,
};

const TEST: &str = include_str!("../../../../fixtures/s9/operator/project/tests/answered.hbt");
const RECORD: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
const READABLE: &str = include_str!("../../../../fixtures/s9/operator/readable.cases");
/// The header's start of each record version, by hand (`fixtures/s15/record7/`): the hand record
/// is of version 4, and a writer of this version (7 since package P3-N3R) writes it with
/// its own `record` and nothing else changed.
const VERSIONS: &str = include_str!("../../../../fixtures/s15/record7/record-version.cases");
const DUT: &[u8] = include_bytes!("../../../../fixtures/s1/project/duts/board_a.dut.toml");
const SIM: &[u8] = include_bytes!("../../../../fixtures/s1/project/duts/board_a.sim.toml");

/// The events of an entity in order, awaited one at a time.
struct Events<E> {
    pending: Rc<RefCell<(VecDeque<E>, Option<Waker>)>>,
    _subscription: gpui::Subscription,
}
impl<E: Clone + 'static> Events<E> {
    fn watch<T: gpui::EventEmitter<E>>(h: &mut AppHarness, entity: &Entity<T>) -> Self {
        let pending = Rc::new(RefCell::new((VecDeque::new(), None::<Waker>)));
        let sink = pending.clone();
        let subscription = h.cx.update(|cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                let mut pending = sink.borrow_mut();
                pending.0.push_back(event.clone());
                if let Some(waker) = pending.1.take() {
                    waker.wake();
                }
            })
        });
        Self {
            pending,
            _subscription: subscription,
        }
    }
    async fn next(&self) -> E {
        poll_fn(|cx| {
            let mut pending = self.pending.borrow_mut();
            match pending.0.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    pending.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

/// Chooses the profile `board_a` from the palette, as a person does.
fn choose_dut(h: &mut AppHarness) {
    editor::run_title(h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, "board_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
}

/// F4, the whole file and the confirmation: a simulation run of the file.
fn start_run(h: &mut AppHarness) {
    crate::run::choices::choose_whole_file(h, "tests/answered.hbt");
    crate::run::choices::confirm_from_choices(h);
}

/// A click on the button `id` in the main window (its label carries `<id>-label`), and what it
/// set off.
fn click(h: &mut AppHarness, id: &str) {
    let mut main = h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(format!("{id}-label").into_boxed_str());
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("no button {id}"));
    main.cx.simulate_click(bounds.center(), Modifiers::none());
    main.draw();
    drop(main);
    h.settle();
}

/// The run once `ready` takes it. The engine's heartbeats go on real time (the lease the test
/// keeps), and the test clock, on which a question's limit runs, moves only while the test
/// thread parks and where the test moves it.
async fn until(
    events: &Events<RunsEvent>,
    what: &str,
    ready: impl Fn(&RunView) -> bool,
) -> Arc<RunView> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = s.current.as_ref().filter(|r| ready(r)) {
                    return run.clone();
                }
                if let Some(run) = &s.current {
                    assert!(
                        run.phase != Phase::Ended || what == "the end",
                        "ended before {what}: {:?}",
                        run.outcome
                    );
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("before {what}: {detail:?}"),
            _ => {}
        }
    }
}

fn asking(run: &RunView, token: u64) -> bool {
    run.person.as_ref().is_some_and(|p| p.asked.token == token)
}

/// The plan replay of the file, opened with F10: where it stands, as the run panel says it.
fn replay_place(h: &AppHarness) -> Option<String> {
    let panel = h.read(|a, _| a.run_panel().unwrap_or_else(|| panic!("no run panel")));
    h.cx.read(|cx| panel.read(cx).replay())
        .map(|frame| frame.position.to_string())
}

/// Acceptance 1 and 3 (the replay), goals 1 and 2. The slips: the engine's host answering `none`
/// for the app (a verdict `판정 불가(운영자 없음)` and no question), a question without its text,
/// file and line or its time left, a button that sends another answer or none, an `operator`
/// that does not let the next line run, the app's `timeout` before the engine's limit or never,
/// the limit measured on the virtual clock, a record other than the hand record of those answers,
/// a question left on the panel after the run, a replay that refuses a plan with a person line or
/// passes over it.
#[gpui::test]
async fn a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers(
    cx: &mut TestAppContext,
) {
    // Alone (package LOAD-8, as LOAD-3's four in `run::stage_five` and `fx_simmon`): the engine
    // holds the run on its real-time lease while the test works, and the heartbeat goes from this
    // test thread's foreground, which the other supervised cases of the test process can starve.
    if hbs_testkit::supervise_alone(
        "fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-ask2");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    // A project of its own: the std types only, as the hand record's registry has them.
    let project = scratch.root().join("person");
    let test = project.join("tests").join("answered.hbt");
    scratch.write(&test, TEST.as_bytes());
    scratch.write(&project.join("duts").join("board_a.dut.toml"), DUT);
    scratch.write(&project.join("duts").join("board_a.sim.toml"), SIM);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    // The real engine holds the run on a lease of 3 s of real time: the lease and the test
    // clock's pulse are taken before any session (package LOAD-8, as `run::real::launch` since
    // LOAD-3), so the heartbeat goes each half second of real time whenever the foreground runs,
    // also while the test draws and clicks between two events of the run. Before, it went only
    // when the test clock moved (`advance_clock` after each event of the run, or a park), which
    // also moved the clock of the questions' limits.
    h.keep_lease();
    h.pulse();
    h.settle();
    h.update(|a, cx| a.open_folder(&project, cx))
        .unwrap_or_else(|error| panic!("opening the project: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_document(&test, NavTarget::Start, cx));
    h.settle();
    let doc = editor::document_at(&h, &test);
    choose_dut(&mut h);
    // The plan replay stands on each person line and walks past it (acceptance 3). Its own
    // command opens it (contract change UXR-C2, package UXR-RUN), and F10 walks it.
    editor::focus_view(&mut h, doc);
    crate::fx_replay::open_replay(&mut h);
    editor::focus_view(&mut h, doc);
    let mut walked = vec![replay_place(&h).unwrap_or_else(|| panic!("no replay"))];
    for _ in 0..4 {
        editor::press(&mut h, "f10");
        h.settle();
        walked.push(replay_place(&h).unwrap_or_else(|| panic!("no replay")));
    }
    let line = |n: u32| format!("계획 재생 · 계획 · answered.hbt · {n}줄");
    assert_eq!(walked, [line(6), line(7), line(8), line(9), line(10)]);
    editor::press(&mut h, "shift-f5");
    h.settle();
    assert_eq!(replay_place(&h), None);
    // The run.
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let events = Events::<RunsEvent>::watch(&mut h, &runs);
    let panel = h.read(|a, _| a.run_panel().unwrap());
    start_run(&mut h);
    for (token, button, words) in [
        (1, "person-yes", "예"),
        (2, "person-confirm", "확인"),
        (3, "person-no", "아니요"),
    ] {
        let run = until(&events, "a question", |r| asking(r, token)).await;
        h.main_window().draw();
        let frame =
            h.cx.read(|cx| panel.read(cx).person())
                .unwrap_or_else(|| panic!("the panel shows no question {token}"));
        let wait = run.person.clone().unwrap_or_else(|| panic!("no question"));
        assert_eq!(frame.text.as_ref(), wait.asked.text);
        if token == 1 {
            assert_eq!(frame.heading.as_ref(), "사람의 답을 기다림 · 질문");
            assert_eq!(frame.text.as_ref(), "Is the LED green?");
            assert_eq!(frame.place.as_ref(), "answered.hbt · 8줄");
            assert_eq!(frame.remaining.as_ref(), "남은 시간 약 60초 · 엔진 시계");
        }
        if token == 2 {
            assert_eq!(frame.heading.as_ref(), "사람의 답을 기다림 · 지시");
            assert_eq!(frame.place.as_ref(), "answered.hbt · 9줄");
        }
        // The button the person presses says the answer in the window's language.
        assert!(
            frame.answers.iter().any(|(_, w, _)| w.as_ref() == words),
            "{token}: {frame:?}"
        );
        click(&mut h, button);
        let sent = h.read(|a, cx| {
            a.models()
                .runs()
                .unwrap()
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .and_then(|r| r.person.clone())
        });
        // The press sent the answer at once (unless the engine's end of the asking came first).
        assert!(
            sent.as_ref()
                .is_none_or(|p| p.asked.token != token || p.answering.is_some()),
            "{token}: the press sent nothing: {sent:?}"
        );
        until(&events, "the question's end", |r| !asking(r, token)).await;
    }
    // The last question is not answered: one millisecond before its limit on the test's clock
    // it is still asked and no answer went; at the limit the app answers `timeout`.
    let run = until(&events, "the last question", |r| asking(r, 4)).await;
    let wait = run.person.clone().unwrap_or_else(|| panic!("no question"));
    let deadline = wait.deadline.unwrap_or_else(|| panic!("no deadline"));
    assert_eq!(deadline - wait.received, Duration::from_secs(60));
    // The parks of the test thread since the question came moved the test clock: what is left
    // is measured from now.
    let left = deadline.saturating_duration_since(h.cx.executor().now());
    assert!(left > Duration::from_millis(1), "{left:?} left");
    // Jump to the observation instant before draining due work: the clock moves at once and
    // each due timer of the test clock (the deadline, the pulse) runs once after it, on the
    // foreground, never before its own due instant. The heartbeat is not on this clock.
    let clock =
        h.cx.executor()
            .dispatcher()
            .as_test()
            .expect("test dispatcher")
            .scheduler()
            .clock();
    clock.advance(left - Duration::from_millis(1));
    h.settle();
    let before = h.read(|a, cx| {
        a.models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .and_then(|r| r.person.clone())
    });
    let before = before.unwrap_or_else(|| panic!("the question went before its limit"));
    assert_eq!((before.asked.token, before.answering), (4, None));
    clock.advance(Duration::from_millis(1));
    h.settle();
    let ended = until(&events, "the end", |r| r.phase == Phase::Ended).await;
    assert_eq!(ended.person, None);
    h.settle();
    assert_eq!(h.cx.read(|cx| panel.read(cx).person()), None);
    let summary = h.cx.read(|cx| panel.read(cx).end_summary());
    assert_eq!(
        summary.map(|(text, _)| text.to_string()).as_deref(),
        Some("판정 · 통과 1 · 실패 1 · 판정 불가(운영자 응답 시간 넘김) 1")
    );
    // The record: its lines after the header are the hand record's byte for byte, and its
    // header is the hand record's outside the masked members.
    let folder = ended
        .folder
        .clone()
        .unwrap_or_else(|| panic!("the run has no record folder"));
    let written = std::fs::read_to_string(folder.join("run.jsonl")).unwrap();
    let body = |text: &str| {
        text.split('\n')
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(body(&written), body(RECORD));
    let hand = scratch
        .root()
        .join("hand")
        .join("20260101T000000Z-00000001");
    // The hand record, its masked members written as a run writes them (by hand, in
    // `readable.cases`), read as the results read a record.
    let mut cases = READABLE.lines();
    assert_eq!(cases.next(), Some("hbs-readable-header 1"));
    let readable = cases.fold(RECORD.to_owned(), |record, case| {
        let (masked, written) = case
            .split_once('\t')
            .unwrap_or_else(|| panic!("a case of two members: {case}"));
        record.replace(masked, written)
    });
    let mut versions = VERSIONS.lines();
    let (
        Some("hbs-record-version 2"),
        Some(_),
        Some(_),
        Some(four),
        Some(_),
        Some(_),
        Some(now),
        None,
    ) = (
        versions.next(),
        versions.next(),
        versions.next(),
        versions.next(),
        versions.next(),
        versions.next(),
        versions.next(),
        versions.next(),
    )
    else {
        panic!("record version fixture shape");
    };
    assert_eq!(readable.matches(four).count(), 1, "a header of version 4");
    let readable = readable.replacen(four, now, 1);
    scratch.write(&hand.join("run.jsonl"), readable.as_bytes());
    // The header of a record read as the results do, its masked members (`hbs_wire.md` 8)
    // cleared.
    let masked = |folder: &Path| {
        let results =
            hbs_runs::fixtures::read_record(folder).unwrap_or_else(|e| panic!("{folder:?}: {e:?}"));
        let mut header = results.header().clone();
        header.tool.version.clear();
        header.run.clear();
        header.started_utc.clear();
        for input in &mut header.inputs {
            input.path.clear();
        }
        header.path_kinds.clear();
        header
    };
    assert_eq!(masked(&folder), masked(&hand));
    drop(h);
    scratch.finish();
}
