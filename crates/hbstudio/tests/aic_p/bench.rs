//! `bench-arming.operate`, `bench-armed.operate` (ACC-7.11, ACC-7.13): an AI operation's bench run
//! waits for the person's own window every time: the arming dialog of a bench that is not armed,
//! the bench run confirmation of one that is, and nothing else stands in for it (the card's
//! [허용], setting 11). The bench is connected (and armed) as the bench panel does it, on the
//! replay engine of a hand script; no device is opened.
use super::{
    Operated, could_not_ko, hand, lines, masked_eq, operated, reference, runs::journal, script,
    tool_calls, tool_results, without_digests,
};
use gpui::{Context, Entity, TestAppContext};
use hbs_assist::operate::{Approval, CardAnswer, CardState, Outcome, Refusal};
use hbs_station::{BenchApproval, BenchRequest, SessionState, Station, StationEvent};
use hbs_view_bench::{ApprovalClosed, ApprovalDialog, BenchRunAnswer, BenchRunConfirmation};
use hbs_workspace::Target;
use std::{cell::RefCell, fs, rc::Rc};

/// The overlay the person's arming dialog is.
const ARMING: &str = "hbstudio.bench.approval";
/// The overlay the bench run confirmation is.
const BENCH_RUN: &str = "hbstudio.bench.run-confirm";

/// The id of the dialog the main window shows, if any.
pub(crate) fn overlay(o: &Operated) -> Option<String> {
    o.h.read(|a, cx| match a.shell().unwrap().read(cx).overlay() {
        Some(hbs_shell::ShellOverlay::Dialog { id }) => Some(id.as_str().to_owned()),
        _ => None,
    })
}

/// Waits until the bench's observation is the engine's answer `revision` and nothing is pending.
async fn revision(o: &Operated, station: &Entity<Station>, revision: u64) {
    station
        .condition::<StationEvent>(&o.h.cx, move |s, _| {
            let bench = &s.snapshot().bench;
            bench.pending.is_none()
                && bench
                    .observation
                    .as_ref()
                    .is_some_and(|r| r.revision == Some(revision))
        })
        .await;
}

/// The bench `desk1` of the project with the DUT profile `board` and the bench target, connected
/// as the bench panel's [연결] does (the replay engine answers revision 1, not armed); armed as
/// the panel's [무장] does when `armed` (revision 2).
pub(crate) async fn connect(o: &mut Operated, armed: bool) {
    connect_as(o, armed, Target::Bench).await
}

/// [`connect`] with `target` the workspace's target (package KEY-G1: a bench connected and
/// armed while the target is still the simulation).
pub(crate) async fn connect_as(o: &mut Operated, armed: bool, target: Target) {
    let bench = o.project.join("desk1.bench.toml");
    fs::write(&bench, b"schema = 1\nname = \"desk1\"\n").unwrap();
    let board = o.project.join("board.dut.toml");
    let (station, context) = o.h.read(|a, _| {
        (
            a.models().station().unwrap().clone(),
            a.models().context().clone(),
        )
    });
    context.update(&mut o.h.cx, |c, cx| {
        c.set(
            Some(board.as_path().into()),
            Some(bench.as_path().into()),
            Some(target),
            cx,
        )
    });
    station
        .update(&mut o.h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    station
        .condition::<StationEvent>(&o.h.cx, |s, _| s.snapshot().session == SessionState::Ready)
        .await;
    let files = Station::bench_files(
        (&bench, &"b".repeat(64)),
        None,
        &[(&board, &"a".repeat(64))],
    )
    .unwrap();
    station
        .update(&mut o.h.cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    revision(o, &station, 1).await;
    if armed {
        station
            .update(&mut o.h.cx, |s, cx| {
                s.request_bench(
                    BenchRequest::Arm(BenchApproval {
                        session: 17,
                        fingerprint: "a".repeat(64),
                        unreadable_protection: vec![],
                        unverified_safety: vec![],
                    }),
                    cx,
                )
            })
            .unwrap();
        revision(o, &station, 2).await;
    }
    o.h.settle();
}

/// The views of type V the app makes from now on, in order (the subscription lives as long
/// as the app).
fn watch<V: 'static>(o: &mut Operated) -> Rc<RefCell<Vec<Entity<V>>>> {
    let made: Rc<RefCell<Vec<Entity<V>>>> = Rc::default();
    let sink = made.clone();
    o.h.cx.update(|cx| {
        cx.observe_new(move |_: &mut V, _, cx: &mut Context<V>| {
            sink.borrow_mut().push(cx.entity());
        })
        .detach()
    });
    made
}

/// The person's press in the last arming dialog, as its buttons do: [취소] (`0`) or [무장]
/// (1), the dialog's answer and then its close.
fn press(o: &mut Operated, dialogs: &Rc<RefCell<Vec<Entity<ApprovalDialog>>>>, choice: usize) {
    let dialog = dialogs.borrow().last().cloned().unwrap();
    dialog.update(&mut o.h.cx, |d, cx| {
        d.answer(choice, cx).unwrap();
        cx.emit(ApprovalClosed);
    });
    o.h.settle();
}

/// The requests the engine received and the script's, each without its digests.
fn requests(o: &Operated, script: &str) -> (Vec<String>, Vec<String>) {
    let got = journal(&o.engine)
        .iter()
        .map(|l| without_digests(l))
        .collect();
    let expected = lines(script, "> ")
        .into_iter()
        .map(without_digests)
        .collect();
    (got, expected)
}

/// `bench-arming.operate`: on a connected bench that is not armed the allowed card opens the
/// person's arming dialog and waits for it; its cancel ends the card `수행하지 못함(무장 확인
/// 취소)` with no arming and no start sent; on the next card the person's [무장] arms and only
/// then the run starts, as the agent's (`requested_by` asked) and the answer's `arming` is
/// `armed_by_person`. Catches a start before the person's answer or before the arming, an
/// arming sent without the person, a cancel taken for an arming, and a start without who
/// started it.
#[gpui::test]
async fn an_unarmed_bench_run_waits_for_the_persons_arming(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::bench::an_unarmed_bench_run_waits_for_the_persons_arming",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("bench-arming.script");
    let mut o = operated(cx, "aic-p-arming", b"language = 'ko'\n", Some(&engine)).await;
    connect(&mut o, false).await;
    let dialogs = watch::<ApprovalDialog>(&mut o);
    let reference = reference("bench-arming.operate");
    let agent = tool_calls(&reference);
    let answers = tool_results(&reference);

    o.send(agent[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(1, CardAnswer::Allow);
    o.until(1, |s| matches!(s, CardState::AwaitingArming(_)))
        .await;
    assert_eq!(overlay(&o).as_deref(), Some(ARMING));
    press(&mut o, &dialogs, 0);
    let (outcome, answered) = o.ended(1).await;
    assert_eq!(could_not_ko(&outcome), "무장 확인 취소");
    assert!(masked_eq(answers[0], &answered), "{answered}");
    assert_eq!(overlay(&o), None);
    let (got, expected) = requests(&o, &engine);
    assert_eq!(
        got,
        expected[..2],
        "no arming and no start after the cancel"
    );

    o.send(agent[1]);
    o.until(2, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(2, CardAnswer::Allow);
    o.until(2, |s| matches!(s, CardState::AwaitingArming(_)))
        .await;
    let (got, _) = requests(&o, &engine);
    assert_eq!(got.len(), 2, "no start before the person arms: {got:?}");
    press(&mut o, &dialogs, 1);
    let (outcome, answered) = o.ended(2).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::Asked,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(answers[1], &answered), "{answered}");
    o.h.settle();
    let (got, expected) = requests(&o, &engine);
    assert_eq!(got, expected);
    o.leave();
}

/// `bench-armed.operate` and the turn's cancel (ACC-7.13): with setting 11 on and the bench
/// armed, every bench run card still waits for the bench run confirmation, whose rows name the
/// run; [시작] starts it (`requested_by` without_approval, `arming` confirmed_by_person), [취소]
/// ends the next card `수행하지 못함(벤치 실행 확인 취소)` with no start, and a third card whose
/// turn is cancelled while its confirmation waits is refused, its window closes and no start
/// goes. Catches setting 11 or the bench's arming taken for the confirmation, a start before
/// [시작], a cancel taken for a start, a confirmation left open after its card ended, and rows
/// that name another bench, profile, file or agent.
#[gpui::test]
async fn an_armed_bench_run_waits_for_the_persons_confirmation(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::bench::an_armed_bench_run_waits_for_the_persons_confirmation",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("bench-armed.script");
    let mut o = operated(
        cx,
        "aic-p-armed",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    connect(&mut o, true).await;
    let made = watch::<BenchRunConfirmation>(&mut o);
    let reference = reference("bench-armed.operate");
    let agent = tool_calls(&reference);
    let answers = tool_results(&reference);

    o.send(agent[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingBenchRun(_)))
        .await;
    assert_eq!(overlay(&o).as_deref(), Some(BENCH_RUN));
    let (got, _) = requests(&o, &engine);
    assert_eq!(got.len(), 3, "no start before [시작]: {got:?}");
    let view = made.borrow().last().cloned().unwrap();
    let rows: Vec<String> = view.read_with(&o.h.cx, |v, _| {
        v.rows().iter().map(|r| r.to_string()).collect()
    });
    assert_eq!(
        rows,
        [
            "벤치 · desk1 · 무장됨",
            "DUT 프로필 · board",
            "테스트 파일 · welcome.hbt · 모든 테스트",
            "디버그 · 끔",
            "에이전트 · Claude · 조작 1",
        ]
    );
    view.update(&mut o.h.cx, |v, cx| v.answer(BenchRunAnswer::Start, cx));
    o.h.settle();
    let (outcome, answered) = o.ended(1).await;
    assert!(
        matches!(
            outcome,
            Outcome::Performed {
                approval: Approval::WithoutApproval,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(masked_eq(answers[0], &answered), "{answered}");
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|run| run.phase == hbs_runs::Phase::Ended)
    })
    .await;
    // Review FU3 A-F3: the bench run's request names its file by the workspace's name, the one
    // `get_run`'s `file` is the project path of (as a simulation's start does); the checked
    // file's final name goes to the engine only. Catches the request made of the final name
    // (`\\?\…`), which `get_run` would give as a bare file name.
    let file = runs.read_with(&o.h.cx, |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .unwrap()
            .request
            .file
            .path
            .clone()
    });
    assert_eq!(&*file, o.project.join("welcome.hbt").as_path());

    o.send(agent[1]);
    o.until(2, |s| matches!(s, CardState::AwaitingBenchRun(_)))
        .await;
    let view = made.borrow().last().cloned().unwrap();
    view.update(&mut o.h.cx, |v, cx| v.answer(BenchRunAnswer::Cancel, cx));
    o.h.settle();
    let (outcome, answered) = o.ended(2).await;
    assert_eq!(could_not_ko(&outcome), "벤치 실행 확인 취소");
    assert!(masked_eq(answers[1], &answered), "{answered}");
    assert_eq!(overlay(&o), None);

    o.send(&hand("c-bench-run-4", &[]));
    o.until(3, |s| matches!(s, CardState::AwaitingBenchRun(_)))
        .await;
    assert_eq!(overlay(&o).as_deref(), Some(BENCH_RUN));
    let turn = o.model.read_with(&o.h.cx, |m, _| m.active_turn().unwrap());
    o.model
        .update(&mut o.h.cx, |m, cx| assert!(m.request_cancel(&turn, cx)));
    let (outcome, _) = o.ended(3).await;
    assert!(
        matches!(
            outcome,
            Outcome::Refused {
                by: Refusal::TurnCancelled,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!(overlay(&o), None, "the confirmation closes with its card");
    o.h.settle();
    let (got, expected) = requests(&o, &engine);
    assert_eq!(got, expected, "one start only, the confirmed one's");
    o.leave();
}

/// Fix round 4's F3 (safety): an AI operation runs only on its own target. A `start_simulation`
/// card waits for the person's pre-run confirmation; meanwhile the person connects the bench,
/// arms it and makes the bench the target; the person's [확인하고 실행] then meets a target that is
/// not the operation's: the card ends `쓸 수 없음(대상 · 벤치 실행)` and the engine receives no
/// start (only the person's connection and arming). Catches a simulation operation that starts
/// a bench run with no arming dialog and no bench run confirmation of its own.
#[gpui::test]
async fn a_simulation_operation_never_starts_on_the_bench(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::bench::a_simulation_operation_never_starts_on_the_bench",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("bench-armed.script");
    let mut o = operated(
        cx,
        "aic-p-target",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    super::runs::accept_energizing(&mut o);
    let allowed = reference("allowed-simulation.operate");
    o.send(tool_calls(&allowed)[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingPreRun(_)))
        .await;
    // The person, meanwhile: the bench connected and armed, the target the bench.
    connect(&mut o, true).await;
    // The person's [확인하고 실행] in the run panel's confirmation (Tab from [취소], Enter).
    crate::scenario::press(&mut o.h, "tab");
    crate::scenario::press(&mut o.h, "enter");
    o.h.settle();
    assert!(
        matches!(o.card(1), Some(CardState::Ended(_))),
        "{:?} {:?}",
        o.card(1),
        overlay(&o)
    );
    let (outcome, _) = o.ended(1).await;
    assert_eq!(super::unavailable_ko(&outcome), "대상 · 벤치 실행");
    o.h.settle();
    let (got, expected) = requests(&o, &engine);
    assert_eq!(
        got,
        expected[..3],
        "no start: the connection and the arming only"
    );
    o.leave();
}

/// Fix round 4's F4: the arming of a `start_bench_run` passes the person's [무장] judgment
/// (`BenchAction::Arm`). On a bench whose observation is stale the button is off; the card ends
/// `쓸 수 없음(그 이유)` while it is checked, no approval is asked and no arming dialog opens.
/// Catches an arming dialog opened where the person's [무장] would not open one.
#[gpui::test]
async fn an_arming_the_persons_button_refuses_opens_no_dialog(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::bench::an_arming_the_persons_button_refuses_opens_no_dialog",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("bench-arming.script");
    let mut o = operated(cx, "aic-p-arm-off", b"language = 'ko'\n", Some(&engine)).await;
    connect(&mut o, false).await;
    let station = o.h.read(|a, _| a.models().station().unwrap().clone());
    let mut stale = (*station.read_with(&o.h.cx, |s, _| s.snapshot())).clone();
    stale.bench.stale = true;
    let why = hbs_view_bench::BenchAction::Arm.unavailable(&stale.bench);
    station.update(&mut o.h.cx, |s, cx| {
        hbs_station::fixtures::publish(s, stale, cx)
    });
    o.h.settle();
    assert!(why.is_some(), "the person's [무장] is off");
    let reference = reference("bench-arming.operate");
    o.send(tool_calls(&reference)[0]);
    o.until(1, |s| {
        matches!(s, CardState::AwaitingApproval | CardState::Ended(_))
    })
    .await;
    let Some(CardState::Ended(outcome)) = o.card(1) else {
        panic!("{:?}", o.card(1));
    };
    assert!(
        matches!(*outcome, Outcome::Unavailable { .. }),
        "{outcome:?}"
    );
    assert_eq!(overlay(&o), None, "no arming dialog");
    o.ended(1).await;
    o.leave();
}

/// Fix round 4's F7: the person presses [무장] in the card's arming dialog and the engine
/// answers the bench still not armed: the card does not perform, and its reason is the
/// bench's state, not `무장 확인 취소` (the person did not cancel). Catches an arming that did
/// not happen told as the person's cancel.
#[gpui::test]
async fn an_arming_that_fails_is_not_told_as_a_cancel(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_p::bench::an_arming_that_fails_is_not_told_as_a_cancel",
        super::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = script("bench-arm-refused.script");
    let mut o = operated(cx, "aic-p-arm-fails", b"language = 'ko'\n", Some(&engine)).await;
    connect(&mut o, false).await;
    let dialogs = watch::<ApprovalDialog>(&mut o);
    let reference = reference("bench-arming.operate");
    o.send(tool_calls(&reference)[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingApproval))
        .await;
    o.answer(1, CardAnswer::Allow);
    o.until(1, |s| matches!(s, CardState::AwaitingArming(_)))
        .await;
    press(&mut o, &dialogs, 1);
    let (outcome, _) = o.ended(1).await;
    let reason = could_not_ko(&outcome);
    assert_ne!(reason, "무장 확인 취소");
    assert!(!reason.is_empty());
    let (got, expected) = requests(&o, &engine);
    assert_eq!(got, expected, "the arming went, no start");
    o.leave();
}
