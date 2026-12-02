//! The bench rerun confirmation of package KEY-G1 in the app (judgment J133, `hbs_view_run.md`
//! KEY-C 1 and 2, `ux.md` 7.1): the person's rerun of a bench run opens the window
//! `hbstudio.run.bench-rerun` before any start request, its first focus is [취소] and Escape
//! cancels with nothing sent; [시작] sends the one start. The bench is connected and armed as
//! the bench panel does it and its first run is an AI operation's, on the replay engine of a
//! hand script (`bench-rerun.script`: `aic_p/bench-armed.script` and the person's rerun, whose
//! start has no `requested_by`); no device is opened.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gpui::{Context, Entity, Focusable, TestAppContext};
use hbs_assist::operate::CardState;
use hbs_view_bench::{BenchRunAnswer, BenchRunConfirmation};

use crate::aic_p::bench::{connect, overlay};
use crate::aic_p::runs::journal;
use crate::aic_p::{Operated, lines, operated, reference, tool_calls, without_digests};

/// The overlay the bench rerun confirmation is.
const RERUN: &str = "hbstudio.run.bench-rerun";

/// The hand replay script of this test.
fn rerun_script() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/key_g1/bench-rerun.script");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The bench run confirmations the app makes from now on, in order.
fn watch(o: &mut Operated) -> Rc<RefCell<Vec<Entity<BenchRunConfirmation>>>> {
    let made: Rc<RefCell<Vec<Entity<BenchRunConfirmation>>>> = Rc::default();
    let sink = made.clone();
    o.h.cx.update(|cx| {
        cx.observe_new(
            move |_: &mut BenchRunConfirmation, _, cx: &mut Context<BenchRunConfirmation>| {
                sink.borrow_mut().push(cx.entity());
            },
        )
        .detach()
    });
    made
}

/// The requests the engine received, without their digests.
fn received(o: &Operated) -> Vec<String> {
    journal(&o.engine)
        .iter()
        .map(|l| without_digests(l))
        .collect()
}

/// How many start requests the engine received.
fn starts(o: &Operated) -> usize {
    let start = hbs_station::ControlMethod::Start.as_str();
    received(o).iter().filter(|l| l.contains(start)).count()
}

/// Waits until the current run is ended and is not the run `before`; gives its id.
async fn ended_run(o: &Operated, before: Option<hbs_runs::RunId>) -> hbs_runs::RunId {
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, move |r, _| {
        r.snapshot()
            .current
            .as_ref()
            .is_some_and(|run| Some(run.id) != before && run.phase == hbs_runs::Phase::Ended)
    })
    .await;
    runs.read_with(&o.h.cx, |r, _| r.snapshot().current.as_ref().unwrap().id)
}

/// Judgment J133 (`hbs_view_run.md` KEY-C 1 and 2): the person's rerun key on a bench run opens
/// the bench rerun confirmation with the run's four rows and no agent's row, its first focus
/// [취소]; nothing goes to the engine while it waits; Escape closes it and starts nothing; the
/// next rerun's [시작] sends exactly one start, the person's (no `requested_by`). Catches a bench
/// rerun that starts with no window, a start before the answer, an Escape or [취소] taken for a
/// start, a first focus on [시작], a window that names an agent, and a [시작] that sends twice.
#[gpui::test]
async fn a_bench_rerun_asks_the_person_and_escape_starts_nothing(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "key_g1::rerun::a_bench_rerun_asks_the_person_and_escape_starts_nothing",
        crate::aic_p::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = rerun_script();
    let mut o = operated(
        cx,
        "key-g1-rerun",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    connect(&mut o, true).await;
    let made = watch(&mut o);
    let reference = reference("bench-armed.operate");
    let agent = tool_calls(&reference);

    // The first bench run: an AI operation's, confirmed by the person.
    o.send(agent[0]);
    o.until(1, |s| matches!(s, CardState::AwaitingBenchRun(_)))
        .await;
    let first = made.borrow().last().cloned().unwrap();
    first.update(&mut o.h.cx, |v, cx| v.answer(BenchRunAnswer::Start, cx));
    o.h.settle();
    o.ended(1).await;
    let first_run = ended_run(&o, None).await;
    o.h.settle();
    assert_eq!(starts(&o), 1);
    assert_eq!(overlay(&o), None);

    // The person's rerun key: the window, and nothing sent.
    let mut main = o.h.main_window();
    main.key("ctrl-shift-f5");
    o.h.settle();
    assert_eq!(overlay(&o).as_deref(), Some(RERUN));
    assert_eq!(made.borrow().len(), 2, "one window for the rerun");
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
        ]
    );
    let (cancel, start) = view.read_with(&o.h.cx, |v, cx| {
        (v.focus_handle(cx), v.start_focus().clone())
    });
    let mut main = o.h.main_window();
    main.draw();
    assert!(main.is_focused(&cancel), "the first focus is [취소]");
    assert!(!main.is_focused(&start));
    assert_eq!(starts(&o), 1, "no start while the window waits");

    // Escape is [취소]: the window closes and nothing starts.
    main.key("escape");
    o.h.settle();
    assert_eq!(overlay(&o), None);
    assert_eq!(starts(&o), 1, "Escape starts nothing");

    // The next rerun's [시작]: one start, the person's.
    let mut main = o.h.main_window();
    main.key("ctrl-shift-f5");
    o.h.settle();
    assert_eq!(overlay(&o).as_deref(), Some(RERUN));
    assert_eq!(made.borrow().len(), 3);
    let view = made.borrow().last().cloned().unwrap();
    assert_eq!(starts(&o), 1);
    view.update(&mut o.h.cx, |v, cx| v.answer(BenchRunAnswer::Start, cx));
    o.h.settle();
    ended_run(&o, Some(first_run)).await;
    o.h.settle();
    assert_eq!(overlay(&o), None);
    let expected: Vec<String> = lines(&engine, "> ")
        .into_iter()
        .map(without_digests)
        .collect();
    assert_eq!(received(&o), expected, "one start per [시작], the person's");
    o.leave();
}
