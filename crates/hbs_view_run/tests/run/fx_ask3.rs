//! FX-ASK3, the run panel's share of what FX-ASK2's review left (`packages/FX-ASK2/review.md`):
//!
//! - F1, C2 and C3, acceptance 2: a bench run of the run panel over the station whose engine is
//!   the replay peer of the hand script `bench-person.peer` (the hand transcript
//!   `fixtures/s9/operator/bench-person.transcript` with the station's heartbeats set aside and
//!   the run's end at the session's end). The engine ends the first asking at its limit by itself
//!   and refuses the panel's `timeout` that came after it; the person's [확인] to the second asking
//!   comes after its limit and is refused as late. No notice, and the panel says how each line
//!   ended (`운영자 응답 시간 넘김`), in both languages. The time left names ux 3's clock and the
//!   question's head is an info label.
//! - F2: the answers of a question take places of their own in the panel's Tab order.
use super::*;
use gpui::{Entity, FocusHandle, Focusable, Modifiers};
use hbs_runs::{
    Known, PersonAsked, PersonLine, PersonReply, PersonWait, RunInputFile, RunRequest, RunTarget,
    Runs, RunsEvent, RunsSnapshot,
};
use hbs_schema::{ClockName, Digest, Nanos, ScopeSeg, StepRef};
use hbs_testkit::{Limits, Role, supervise};
use hbs_ui::UiLanguage::{English, Korean};
use hbs_view_run::{RunPanel, RunPanelEvent};
use std::time::Instant;

const SCRIPT: &str = include_str!("bench-person.peer");

/// The script's bench run: its test file, profile and run digest by hand.
fn request(scratch: &Path) -> RunRequest {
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
        target: RunTarget::Bench { session: 7 },
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest("b"),
        out: scratch.into(),
    }
}

/// What the run model published, in order: each current run's line end and question, and each
/// control error.
#[derive(Clone, Debug)]
enum Seen {
    Run {
        asked: Option<u64>,
        end: Option<(u64, Known<PersonReply>)>,
    },
    Error(String),
}

/// The control method a line names, found by the method's quoted spelling.
fn method(line: &str) -> &'static str {
    hbs_station::ControlMethod::ALL
        .into_iter()
        .map(|method| method.as_str())
        .find(|name| line.contains(&format!("\"{name}\"")))
        .unwrap_or_else(|| panic!("control line without a known method: {line}"))
}

/// The engine received the request lines of `script`, apart from the station's heartbeats: by
/// their methods, and exactly where the script masks nothing (this crate has no masking).
fn assert_sent(program: &Path, script: &str) {
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(program))
        .unwrap_or_else(|e| panic!("journal: {e}"));
    let aside = script
        .lines()
        .find_map(|line| line.strip_prefix("! aside "))
        .unwrap_or_else(|| panic!("the script sets the heartbeat aside"));
    let sent = journal
        .lines()
        .filter(|line| !line.starts_with(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
        .filter(|line| !line.starts_with(aside))
        .collect::<Vec<_>>();
    let expected = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>();
    assert_eq!(
        sent.iter().map(|line| method(line)).collect::<Vec<_>>(),
        expected.iter().map(|line| method(line)).collect::<Vec<_>>()
    );
    for (sent, expected) in sent.iter().zip(&expected) {
        if !expected.contains('*') {
            assert_eq!(sent, expected);
        }
    }
}

/// Waits until the current run satisfies `ready`. A notice on the panel before that fails the
/// test: no notice is right here.
async fn run_reaches(
    cx: &TestAppContext,
    panel: &Entity<RunPanel>,
    runs: &Entity<Runs>,
    what: &str,
    ready: impl Fn(&hbs_runs::RunView) -> bool,
) {
    let model = runs.clone();
    panel
        .condition::<RunPanelEvent>(cx, move |p, cx| {
            p.frame().message.is_some()
                || model
                    .read(cx)
                    .snapshot()
                    .current
                    .as_deref()
                    .is_some_and(&ready)
        })
        .await;
    assert_eq!(
        panel.read_with(cx, |p, _| p.frame().message),
        None,
        "notice before {what}"
    );
}

fn asked(run: &hbs_runs::RunView, token: u64) -> bool {
    run.person.as_ref().is_some_and(|p| p.asked.token == token)
}

/// The control errors the model published.
fn errors(seen: &[Seen]) -> Vec<&str> {
    seen.iter()
        .filter_map(|s| match s {
            Seen::Error(text) => Some(text.as_str()),
            Seen::Run { .. } => None,
        })
        .collect()
}

fn drawn(v: &mut VisualTestContext, selector: String) -> bool {
    v.debug_bounds(Box::leak(selector.into_boxed_str()))
        .is_some()
}

/// F1, C2 and C3 (acceptance 2). The slips: a notice for the engine's own end of an asking or for
/// the refusal of the panel's `timeout` behind it (F1), the line's end not shown or shown as
/// answered (`확인`) when the record holds `timeout` (C2), a clock name outside ux 3 in the time
/// left or a warning icon on the question's head (C3), the end left after the run.
#[gpui::test]
async fn a_bench_line_the_engine_ended_shows_its_end_without_a_notice(cx: &mut TestAppContext) {
    if supervise(
        "run::fx_ask3::a_bench_line_the_engine_ended_shows_its_end_without_a_notice",
        Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == Role::Supervisor
    {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("run-panel-fx-ask3");
    let program = scratch.join("hbs.exe");
    let test = std::env::current_exe().unwrap_or_else(|e| panic!("test executable: {e}"));
    let peer = test
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("build directory"))
        .join("hbs-peer.exe");
    fs::copy(peer, &program).unwrap_or_else(|e| panic!("built replay peer: {e}"));
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT)
        .unwrap_or_else(|e| panic!("scratch replay script: {e}"));
    let place = EnginePlace::new(Arc::<Path>::from(program.as_path()))
        .unwrap_or_else(|| panic!("expected absolute test engine path"));
    let station = cx.new(|cx| Station::new(Some(place), cx));
    let appearance = Rc::new(RefCell::new(None::<Entity<hbs_ui::UiAppearance>>));
    let keep = appearance.clone();
    let (mut v, panel, services) = crate::support::open(cx, |_, s, a, w, c| {
        keep.replace(Some(a.clone()));
        let s = RunServices::new(
            station.clone(),
            s.runs(),
            s.documents(),
            s.analysis(),
            s.navigator(),
            s.context(),
            s.project(),
        );
        create_run_panel(s, a, 0, w, c)
    });
    let appearance = appearance
        .borrow()
        .clone()
        .unwrap_or_else(|| panic!("panel appearance"));
    let runs = services.runs();
    let seen = Rc::new(RefCell::new(Vec::<Seen>::new()));
    let sink = seen.clone();
    let forward = runs.clone();
    let run_request = request(&scratch);
    let subscriptions = v.update(|_, cx| {
        [
            cx.subscribe(&station, move |_, event: &StationEvent, cx| match event {
                StationEvent::SessionReady {
                    generation,
                    control,
                } => {
                    forward
                        .update(cx, |r, cx| {
                            r.start(
                                session(*generation),
                                control.clone(),
                                run_request.clone(),
                                cx,
                            )
                        })
                        .unwrap_or_else(|e| panic!("start: {e:?}"));
                }
                StationEvent::Control { generation, event } => forward
                    .update(cx, |r, cx| r.receive(*generation, event, cx))
                    .unwrap_or_else(|e| panic!("receive: {e:?}")),
                _ => {}
            }),
            cx.subscribe(&runs, move |_, event: &RunsEvent, _| match event {
                RunsEvent::Changed(snapshot) => {
                    if let Some(run) = &snapshot.current {
                        sink.borrow_mut().push(Seen::Run {
                            asked: run.person.as_ref().map(|p| p.asked.token),
                            end: run
                                .person_end
                                .as_ref()
                                .map(|e| (e.asked.token, e.answer.clone())),
                        });
                    }
                }
                RunsEvent::ControlError { detail, .. } => {
                    sink.borrow_mut().push(Seen::Error(detail.english.clone()))
                }
                _ => {}
            }),
        ]
    });
    v.executor().allow_parking();
    v.update(|_, cx| station.update(cx, |s, cx| s.start_session(cx)))
        .unwrap_or_else(|e| panic!("session: {e:?}"));

    // The first asking: the time left on ux 3's clock, the head an info label.
    run_reaches(&v, &panel, &runs, "the first asking", |r| asked(r, 1)).await;
    draw(&mut v);
    let question = v
        .update(|_, cx| panel.read(cx).person())
        .unwrap_or_else(|| panic!("no question"));
    assert_eq!(question.heading.as_ref(), "사람의 답을 기다림 · 질문");
    assert_eq!(question.remaining.as_ref(), "남은 시간 약 2초 · 엔진 시계");
    assert!(drawn(
        &mut v,
        "status:info.svg:사람의 답을 기다림 · 질문".into()
    ));
    assert!(!drawn(
        &mut v,
        "status:triangle-alert.svg:사람의 답을 기다림 · 질문".into()
    ));
    // Nobody answers: at the model's limit the panel's model answers `timeout`, after the
    // engine's own end of the asking (the script's order); the refusal is no notice.
    let deadline = v
        .update(|_, cx| runs.read(cx).snapshot().current.clone())
        .and_then(|r| r.person.clone())
        .and_then(|wait| wait.deadline)
        .unwrap_or_else(|| panic!("no deadline"));
    let left = deadline.saturating_duration_since(v.executor().now());
    v.executor().advance_clock(left);
    run_reaches(&v, &panel, &runs, "the second asking", |r| asked(r, 2)).await;
    let timeout = Known::Known(PersonReply::Timeout);
    {
        let seen = seen.borrow();
        assert_eq!(errors(&seen), Vec::<&str>::new());
        assert!(
            seen.iter().any(|s| matches!(s, Seen::Run { asked: None, end: Some((1, answer)) } if *answer == timeout)),
            "the first line's end did not stand: {seen:?}"
        );
    }
    // The person presses [확인] after the engine's limit: refused as late, no notice, and the
    // line's end is the engine's `timeout`, not the answer.
    draw(&mut v);
    let bounds = v
        .debug_bounds("person-confirm-label")
        .unwrap_or_else(|| panic!("no [확인]"));
    v.simulate_click(bounds.center(), Modifiers::none());
    run_reaches(&v, &panel, &runs, "the second line's end", |r| {
        r.person.is_none() && r.person_end.as_ref().is_some_and(|e| e.asked.token == 2)
    })
    .await;
    draw(&mut v);
    assert_eq!(v.update(|_, cx| panel.read(cx).person()), None);
    for (lang, heading, place) in [
        (Korean, "지시 · 운영자 응답 시간 넘김", "answered.hbt · 9줄"),
        (
            English,
            "Instruction · Operator did not answer in time",
            "answered.hbt · line 9",
        ),
    ] {
        v.update(|_, cx| appearance.update(cx, |a, cx| a.set_language(lang, cx)));
        draw(&mut v);
        let end = v
            .update(|_, cx| panel.read(cx).person_end())
            .unwrap_or_else(|| panic!("{lang:?}: no end of the line"));
        assert_eq!(
            (
                end.token,
                end.heading.as_ref(),
                end.text.as_ref(),
                end.place.as_ref()
            ),
            (2, heading, "Press the reset button", place),
            "{lang:?}"
        );
        assert!(
            drawn(&mut v, format!("status:triangle-alert.svg:{heading}")),
            "{lang:?}"
        );
        assert_eq!(v.update(|_, cx| panel.read(cx).frame().message), None);
    }
    assert_eq!(errors(&seen.borrow()), Vec::<&str>::new());
    // The run ends on the session's end: no end of a line outlives it.
    v.update(|_, cx| station.update(cx, |s, cx| s.end_session(cx)))
        .unwrap_or_else(|e| panic!("end session: {e:?}"));
    run_reaches(&v, &panel, &runs, "the run's end", |r| {
        r.phase == Phase::Ended
    })
    .await;
    station
        .condition::<StationEvent>(&v, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    draw(&mut v);
    assert_eq!(v.update(|_, cx| panel.read(cx).person_end()), None);
    drop(subscriptions);
    assert_sent(&program, SCRIPT);
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// A hand run asking an `ask` at line 8 of its test file, received at `now`.
fn asking(now: Instant) -> RunsSnapshot {
    let mut snapshot = fixtures::running();
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    run.person = Some(Arc::new(PersonWait {
        asked: Arc::new(PersonAsked {
            run: "example".into(),
            token: 3,
            line: Known::Known(PersonLine::Ask),
            step: StepRef {
                input: hbs_schema::fixtures::digest('a'),
                line: 8,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
            },
            text: "Is the LED green?".into(),
            limit_ms: 60_000,
            at: (Known::Known(ClockName::Virtual), Nanos(0)),
            until: Nanos(60_000_000_000),
        }),
        received: now,
        deadline: Some(now + Duration::from_secs(60)),
        answering: None,
    }));
    snapshot
}

/// The tab indices of the panel's handles in the Tab order from its own handle, once round.
fn tab_order(v: &mut VisualTestContext, panel: &Entity<RunPanel>) -> Vec<isize> {
    let root = v.update(|_, cx| panel.read(cx).focus_handle(cx));
    v.update(|w, cx| w.focus(&root, cx));
    draw(v);
    let mut visited: Vec<FocusHandle> = vec![root];
    for _ in 0..64 {
        v.update(|w, cx| w.focus_next(cx));
        draw(v);
        let Some(focused) = v.update(|w, cx| w.focused(cx)) else {
            break;
        };
        if visited.contains(&focused) {
            break;
        }
        visited.push(focused);
    }
    visited.iter().map(|handle| handle.tab_index).collect()
}

/// F2. While a question stands, its answers are two more stops of the Tab order, and no handle
/// the order visits shares its place with another (Tab goes through the panel in one order).
/// The slip: the answers at the places of the breakpoint list's buttons (`tab_index + 11`, `+ 12`),
/// so Tab passes the panel's top among the list at its bottom.
#[gpui::test]
fn the_answers_of_a_question_take_their_own_places_in_the_tab_order(cx: &mut TestAppContext) {
    let (mut v, panel, services) =
        crate::support::open(cx, |_, s, a, w, c| create_run_panel(s, a, 0, w, c));
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| fixtures::publish(r, fixtures::running(), cx))
    });
    draw(&mut v);
    let without = tab_order(&mut v, &panel);
    let now = v.executor().now();
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| fixtures::publish(r, asking(now), cx))
    });
    draw(&mut v);
    assert!(v.update(|_, cx| panel.read(cx).person()).is_some());
    let with = tab_order(&mut v, &panel);
    let mut places = with.clone();
    places.sort_unstable();
    places.dedup();
    assert_eq!(
        places.len(),
        with.len(),
        "two handles share a place: {with:?}"
    );
    let answers = with.iter().filter(|place| !without.contains(place)).count();
    assert_eq!(
        (answers, with.len()),
        (2, without.len() + 2),
        "{without:?} {with:?}"
    );
}
