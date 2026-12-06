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
use hbs_workspace::Target;

use crate::aic_p::bench::{connect, connect_as, overlay};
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
/// palette's `실행: 마지막 실행 다시` and the run panel's button open it too (review F4), the
/// palette's [취소] starts nothing; the button's [시작] sends exactly one start, the person's (no
/// `requested_by`). Catches a bench rerun that starts with no window on any of the three ways, a
/// start before the answer, an Escape or [취소] taken for a start, a first focus on [시작], a
/// window that names an agent, and a [시작] that sends twice.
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

    // The palette's way (review F4): the same window; its [취소] starts nothing.
    crate::scenario::run_title(&mut o.h, "실행: 마지막 실행 다시");
    o.h.settle();
    assert_eq!(overlay(&o).as_deref(), Some(RERUN));
    assert_eq!(made.borrow().len(), 3, "the palette asks too");
    assert_eq!(starts(&o), 1);
    let view = made.borrow().last().cloned().unwrap();
    view.update(&mut o.h.cx, |v, cx| v.answer(BenchRunAnswer::Cancel, cx));
    o.h.settle();
    assert_eq!(overlay(&o), None);
    assert_eq!(starts(&o), 1, "[취소] starts nothing");

    // The run panel's button (review F4), then [시작]: one start, the person's. The run panel is
    // brought forward first: a run that did not end cleanly brought the results forward
    // (package UXR-RUN, contract change UXR-C2).
    let shell = crate::start::shell(&o.h);
    let mut main = o.h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RUN, false, w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("showing the run panel: {e:?}"));
    main.draw();
    let bounds = main
        .cx
        .debug_bounds("run-rerun-icon")
        .unwrap_or_else(|| panic!("no rerun button drawn"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
    o.h.settle();
    assert_eq!(overlay(&o).as_deref(), Some(RERUN));
    assert_eq!(made.borrow().len(), 4, "the button asks too");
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

/// The person's last run planted in the runs model: the simulation of `welcome.hbt` with the DUT
/// profile `board`, ended.
fn simulated_last_run(o: &mut Operated) {
    let mut last = hbs_runs::fixtures::request();
    last.target = hbs_runs::RunTarget::Simulated;
    last.file.path = o.project.join("welcome.hbt").as_path().into();
    let profile = hbs_runs::RunInputFile {
        path: o.project.join("board.dut.toml").as_path().into(),
        digest: last.profile_chain[0].digest.clone(),
    };
    last.inputs = std::sync::Arc::from([last.file.clone(), profile.clone()]);
    last.profile_chain = std::sync::Arc::from([profile]);
    let mut snapshot = hbs_runs::fixtures::ended();
    snapshot.last = Some(std::sync::Arc::new(last));
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.update(&mut o.h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, snapshot, cx)
    });
    o.h.settle();
}

/// Whether the run panel shows the pre-run confirmation of the accepted line of
/// `accept_energizing`.
fn review_shown(o: &mut Operated) -> bool {
    let mut main = o.h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(hbs_ui::text_selector("    wait 1 ms").into_boxed_str());
    main.cx.debug_bounds(selector).is_some()
}

/// The app whose last run was the person's simulation, its rerun waiting for the pre-run
/// confirmation of an accepted line, and meanwhile the bench connected and armed with the target
/// still the simulation; nothing started. The engine is `bench-armed.script`'s replay.
async fn rerun_waiting(cx: &mut TestAppContext, name: &str) -> (Operated, String) {
    let engine = crate::aic_p::script("bench-armed.script");
    let mut o = operated(
        cx,
        name,
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    simulated_last_run(&mut o);
    crate::aic_p::runs::accept_energizing(&mut o);
    let mut main = o.h.main_window();
    main.key("ctrl-shift-f5");
    o.h.settle();
    assert!(review_shown(&mut o), "the rerun's pre-run confirmation");
    assert_eq!(overlay(&o), None);
    connect_as(&mut o, true, Target::Simulation).await;
    assert!(review_shown(&mut o));
    assert_eq!(starts(&o), 0);
    (o, engine)
}

/// The target is now the bench: the person's [확인하고 실행] (Tab from [취소], Enter) on the
/// rerun's pre-run confirmation, and on the bench start's own (its request is another one), opens
/// the bench rerun confirmation and sends no start; its Escape starts nothing. The engine got the
/// connection and the arming only.
fn the_bench_start_asks(o: &mut Operated, engine: &str) {
    let target =
        o.h.read(|a, cx| a.models().context().read(cx).snapshot().target);
    assert_eq!(target, Some(Target::Bench));
    crate::scenario::press(&mut o.h, "tab");
    crate::scenario::press(&mut o.h, "enter");
    o.h.settle();
    assert!(
        review_shown(o),
        "the bench start's own pre-run confirmation"
    );
    assert_eq!(starts(o), 0);
    crate::scenario::press(&mut o.h, "tab");
    crate::scenario::press(&mut o.h, "enter");
    o.h.settle();
    assert_eq!(
        overlay(o).as_deref(),
        Some(RERUN),
        "the bench rerun confirmation"
    );
    assert_eq!(starts(o), 0, "no start before [시작]");
    o.h.main_window().key("escape");
    o.h.settle();
    assert_eq!(overlay(o), None);
    let expected: Vec<String> = lines(engine, "> ")
        .into_iter()
        .map(without_digests)
        .collect();
    assert_eq!(
        received(o),
        expected[..3],
        "the connection and the arming only"
    );
}

/// Judgment J149 on review KEY-G1 F1, the person's way: the last run was a simulation; while
/// its rerun waits for the pre-run confirmation, the person chooses the bench as the target
/// (`작업공간: 대상 고르기`, [벤치]); the rerun that then starts on the bench asks the bench rerun
/// confirmation and sends nothing before it. Catches the window asked by the last run's target.
#[gpui::test]
async fn a_rerun_whose_target_the_person_made_the_bench_asks(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "key_g1::rerun::a_rerun_whose_target_the_person_made_the_bench_asks",
        crate::aic_p::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let (mut o, engine) = rerun_waiting(cx, "key-g1-rerun-person").await;
    crate::scenario::run_title(&mut o.h, "작업공간: 대상 고르기");
    o.h.settle();
    let prompt = o.h.read(|a, cx| a.shell().unwrap().read(cx).overlay());
    assert_eq!(
        prompt,
        Some(hbs_shell::ShellOverlay::Prompt {
            id: "hbstudio.choose-target".into()
        })
    );
    // [취소] first; Right twice is [벤치].
    crate::scenario::press(&mut o.h, "right");
    crate::scenario::press(&mut o.h, "right");
    crate::scenario::press(&mut o.h, "enter");
    o.h.settle();
    the_bench_start_asks(&mut o, &engine);
    o.leave();
}

/// Judgment J149 on review KEY-G1 F1, the AI's way: as above, but the target becomes the bench
/// by an AI operation `choose_target` (approval off). Catches the same, on the AI's path.
#[gpui::test]
async fn a_rerun_whose_target_an_ai_made_the_bench_asks(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "key_g1::rerun::a_rerun_whose_target_an_ai_made_the_bench_asks",
        crate::aic_p::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let (mut o, engine) = rerun_waiting(cx, "key-g1-rerun-ai").await;
    o.send(&crate::aic_p::hand("c8-pick-bench", &[]));
    let (outcome, _) = o.ended(1).await;
    assert!(
        matches!(outcome, hbs_assist::operate::Outcome::Performed { .. }),
        "{outcome:?}"
    );
    the_bench_start_asks(&mut o, &engine);
    o.leave();
}

/// Review UXR-RUN2 F1 (package UXR-FIN): the run panel's bench rerun of the failed tests goes
/// through the assembly to the bench rerun confirmation with the line the command said and the
/// names, one row each, in the window's language; nothing starts while it waits and Escape starts
/// nothing. The rerun is the panel's event as `실행: 실패한 것만 다시 실행` gives it on a bench
/// run (`hbs_view_run`'s `key_g1` tests see the panel give it). Catches the assembly building the
/// request with `rerun_line: None`, or the names joined into one `Test` again, or a scope of the
/// whole file.
#[gpui::test]
async fn a_bench_rerun_of_the_failed_tests_shows_its_line_and_names(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "key_g1::rerun::a_bench_rerun_of_the_failed_tests_shows_its_line_and_names",
        crate::aic_p::LIMITS,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let engine = rerun_script();
    let mut o = operated(
        cx,
        "key-g1-rerun-failed",
        b"language = 'ko'\nagent_operations_without_approval = true\n",
        Some(&engine),
    )
    .await;
    connect(&mut o, true).await;
    let made = watch(&mut o);
    let names: std::sync::Arc<[std::sync::Arc<str>]> = ["Fails", "Errs"]
        .into_iter()
        .map(std::sync::Arc::from)
        .collect();
    let rerun = hbs_view_run::BenchRerun {
        profile: o.project.join("board.dut.toml").as_path().into(),
        file: o.project.join("welcome.hbt").as_path().into(),
        scope: hbs_runs::RunScope::Tests(names),
        debug: false,
        tests_line: Some(hbs_schema::language::LocalizedText {
            english: "2 tests to run again · Failed 1 · Error 1".into(),
            korean: "다시 돌릴 테스트 2개 · 실패 1 · 오류 1".into(),
        }),
    };
    let panel = o.h.read(|a, _| a.run_panel().unwrap());
    panel.update(&mut o.h.cx, |_, cx| {
        cx.emit(hbs_view_run::RunPanelEvent::BenchRerun(rerun))
    });
    o.h.settle();
    assert_eq!(overlay(&o).as_deref(), Some(RERUN));
    let view = made.borrow().last().cloned().unwrap();
    let rows: Vec<String> = view.read_with(&o.h.cx, |v, _| {
        v.rows().iter().map(|r| r.to_string()).collect()
    });
    assert_eq!(
        rows,
        [
            "벤치 · desk1 · 무장됨",
            "DUT 프로필 · board",
            "테스트 파일 · welcome.hbt · 테스트 2개",
            "다시 돌릴 테스트 2개 · 실패 1 · 오류 1",
            "테스트 · Fails",
            "테스트 · Errs",
            "디버그 · 끔",
        ]
    );
    assert_eq!(starts(&o), 0, "no start while the window waits");
    o.h.main_window().key("escape");
    o.h.settle();
    assert_eq!(overlay(&o), None);
    assert_eq!(starts(&o), 0, "Escape starts nothing");
    o.leave();
}
