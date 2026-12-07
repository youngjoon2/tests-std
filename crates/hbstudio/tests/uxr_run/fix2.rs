//! Fix round 2 of package UXR-RUN (the separate review's F1, F2, F3): the direct start's review
//! of accepted lines is on the run panel and answered there; a direct start whose target,
//! profile or bench moved while it was prepared ends with no start request; and the run panel's
//! own defences (no bench run, no hidden save) hold without the host's judgment before them.
use super::*;
use crate::fx_start::{Events, ended, watch};
use hbs_runs::{Phase, RunsEvent};
use hbs_station::{SessionEnd, SessionState, StationEvent};
use hbs_view_run::RunPanelEvent;
use std::{
    future::{Future, poll_fn},
    pin::pin,
    task::Poll,
    time::Duration,
};

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise_alone(
        name,
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
}

/// The path of the open boot file, as the run panel's direct start takes it.
fn boot_file(h: &AppHarness, doc: DocumentId) -> std::sync::Arc<std::path::Path> {
    editor::snapshot(h, doc).path.clone()
}

/// The run panel's next notice (its message line's words, in Korean).
async fn panel_notice(events: &Events<RunPanelEvent>) -> String {
    loop {
        if let RunPanelEvent::Notice(words) = events.next().await {
            return words.korean.clone();
        }
    }
}

/// The run the runs' model holds next.
async fn run_begins(runs: &Events<RunsEvent>) -> hbs_runs::RunId {
    loop {
        if let RunsEvent::Changed(snapshot) = runs.next().await
            && let Some(run) = &snapshot.current
        {
            return run.id;
        }
    }
}

/// The words of a direct start that ends with no start request: the panel's next notice. A run
/// that begins instead fails the case there and then, not at the case's limit.
pub(crate) async fn ended_with_no_request(
    notices: &Events<RunPanelEvent>,
    runs: &Events<RunsEvent>,
) -> String {
    let mut notice = pin!(panel_notice(notices));
    let mut run = pin!(run_begins(runs));
    poll_fn(|cx| {
        if let Poll::Ready(id) = run.as_mut().poll(cx) {
            panic!("the direct start began the run {id:?}");
        }
        notice.as_mut().poll(cx)
    })
    .await
}

/// Waits until no engine session is open: none was started, or the one started has ended, its
/// engine's process included (exit code 0). A direct start that ends with no request ends the
/// session it started, and until that engine has exited the panel refuses the next start
/// (`엔진 세션이 열려 있음`). The notice does not wait for that exit, so a case that starts again
/// does (GATE-FIX). The exit is the station's own event; the case's limit bounds the wait.
pub(crate) async fn no_session_is_open(h: &AppHarness, session: &Events<StationEvent>) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    loop {
        match &h.cx.read(|cx| station.read(cx).snapshot()).session {
            SessionState::Idle => return,
            SessionState::Ended(end) => {
                assert_eq!(*end, SessionEnd::Exited { code: 0 });
                return;
            }
            _ => {}
        }
        session.next().await;
    }
}

/// F1. The record of accepted changes cannot be read, so every start reviews first. Ctrl+F5 on
/// a simulation shows that review on the run panel (no run settings are open); its first focus
/// is [취소], and Enter on it starts nothing and ends the review. Ctrl+F5 again shows it again,
/// and [확인하고 실행] (Tab, then Enter) starts the run, which ends. Catches a direct start stuck in a review no
/// place draws, which no one could answer or cancel.
#[gpui::test]
async fn a_direct_starts_review_is_on_the_panel_and_answered_there(cx: &mut TestAppContext) {
    if supervised("uxr_run::fix2::a_direct_starts_review_is_on_the_panel_and_answered_there") {
        return;
    }
    let scratch = ScratchApp::new("uxr-run-review");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch
            .folders()
            .local
            .join(hbs_runs::reviewed_input::RECORD_FILE),
        b"not a record\n",
    );
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = boot(&mut h, &scratch);
    choose_dut(&mut h);
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run_events = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    let review_drawn = |h: &mut AppHarness| {
        let mut main = h.main_window();
        main.draw();
        main.cx.debug_bounds("reviewed-run-lines").is_some()
    };
    editor::focus_view(&mut h, doc);
    press(&mut h, "ctrl-f5");
    assert_eq!(settings_debug(&h), None, "no run settings");
    assert!(review_drawn(&mut h), "the review is on the run panel");
    assert!(!started(&h));
    // [취소] has the focus: Enter cancels, nothing starts.
    press(&mut h, "enter");
    assert!(!review_drawn(&mut h), "the review ended");
    assert!(!started(&h), "a cancelled review starts nothing");
    assert_eq!(entry_reason(&h, false), None, "the entries are on again");
    // Again, and [확인하고 실행]: the run starts and ends.
    editor::focus_view(&mut h, doc);
    press(&mut h, "ctrl-f5");
    assert!(review_drawn(&mut h), "the review again");
    // Tab goes from [취소] to [확인하고 실행], and Enter confirms: the run starts.
    press(&mut h, "tab");
    press(&mut h, "enter");
    assert!(!review_drawn(&mut h), "[확인하고 실행] ended the review");
    let run = ended(&mut h, &run_events, &session, 1).await.remove(0);
    assert_eq!(
        run.outcome.as_ref().map(|o| o.cause.clone()),
        Some(hbs_runs::EndCause::Finished)
    );
    drop(h);
    scratch.finish();
}

/// F2. A direct start on the simulation whose target becomes the bench while it is prepared
/// (the session starting, or a debug run's breakpoints resolving) ends with no start request:
/// no run starts and the panel says `직행 시작이 시작 요청 없이 끝남 · 대상이 바뀜`. The same for
/// a DUT profile changed meanwhile. Catches a direct start that takes the target it finds at
/// its request (a bench run without the person's window), and one that runs other inputs than
/// the ones the person started.
#[gpui::test]
async fn a_direct_start_whose_target_or_profile_moved_ends_with_no_request(
    cx: &mut TestAppContext,
) {
    if supervised(
        "uxr_run::fix2::a_direct_start_whose_target_or_profile_moved_ends_with_no_request",
    ) {
        return;
    }
    let scratch = ScratchApp::new("uxr-run-moved");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = boot(&mut h, &scratch);
    choose_dut(&mut h);
    let panel = panel(&h);
    let notices = Events::<RunPanelEvent>::watch(&mut h, &panel);
    let (runs, session) = watch(&mut h);
    let context = h.read(|a, _| a.models().context().clone());
    let file = boot_file(&h, doc);
    let ecu_b: std::sync::Arc<std::path::Path> =
        std::sync::Arc::from(scratch.project_path("duts/ecu_b.dut.toml").as_path());
    let ecu_a = dut(&h);
    for (debug, change, why) in [
        (false, "target", "대상이 바뀜"),
        (true, "target", "대상이 바뀜"),
        (false, "profile", "DUT 프로필이 바뀜"),
    ] {
        // The start and the change in one update: the start waits for its session (or its
        // breakpoints) when the change comes.
        let started_now = h.cx.update(|cx| {
            let started = panel.update(cx, |p, cx| p.start_direct(file.clone(), None, debug, cx));
            context.update(cx, |c, cx| {
                let now = c.snapshot();
                match change {
                    "target" => c.set(now.dut.clone(), now.bench.clone(), Some(Target::Bench), cx),
                    _ => c.set(Some(ecu_b.clone()), now.bench.clone(), now.target, cx),
                }
            });
            started
        });
        assert!(started_now.is_ok(), "{debug} {change}: {started_now:?}");
        let said = ended_with_no_request(&notices, &runs).await;
        assert_eq!(
            said,
            format!("직행 시작이 시작 요청 없이 끝남 · {why}"),
            "{debug} {change}"
        );
        no_session_is_open(&h, &session).await;
        h.settle();
        assert!(!started(&h), "{debug} {change}: no run started");
        // Back to the simulation and `ecu_a` for the next case.
        h.cx.update(|cx| {
            context.update(cx, |c, cx| {
                let now = c.snapshot();
                c.set(
                    ecu_a.clone(),
                    now.bench.clone(),
                    Some(Target::Simulation),
                    cx,
                )
            })
        });
        h.settle();
    }
    drop(h);
    scratch.finish();
}

/// F3. The run panel's own defences, with no judgment of the host before them: a direct start
/// on the bench target is refused (`벤치 실행은 실행 설정 창에서 시작함`), and one whose input has
/// unsaved edits saves nothing: it ends with `저장 안 된 편집 …` and the document stays unsaved.
/// Catches the second defence against a bench run removed, and a direct start that saves the
/// person's edits in silence when its inputs became unsaved after the host's look.
#[gpui::test]
async fn the_panels_direct_start_refuses_the_bench_and_saves_nothing(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-run-defences");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    let doc = boot(&mut h, &scratch);
    choose_dut(&mut h);
    let panel = panel(&h);
    let file = boot_file(&h, doc);
    set_target(&mut h, Target::Bench);
    let refused =
        h.cx.update(|cx| panel.update(cx, |p, cx| p.start_direct(file.clone(), None, false, cx)));
    assert_eq!(
        refused.map_err(|e| e.text(hbs_ui::UiLanguage::Korean)),
        Err("쓸 수 없음(벤치 실행은 실행 설정 창에서 시작함)".to_owned())
    );
    set_target(&mut h, Target::Simulation);
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_end(&text, 1));
    editor::type_scalars(&mut h, " ");
    h.settle();
    assert!(editor::snapshot(&h, doc).dirty);
    let notices = Events::<RunPanelEvent>::watch(&mut h, &panel);
    let started_now =
        h.cx.update(|cx| panel.update(cx, |p, cx| p.start_direct(file.clone(), None, false, cx)));
    h.settle();
    let said = match started_now {
        Err(e) => e.text(hbs_ui::UiLanguage::Korean),
        Ok(()) => panel_notice(&notices).await,
    };
    assert!(said.contains("저장 안 된 편집"), "{said}");
    assert!(editor::snapshot(&h, doc).dirty, "nothing was saved");
    assert!(!started(&h));
    let phase = h.read(|a, cx| {
        a.models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .map(|r| r.phase)
    });
    assert_ne!(phase, Some(Phase::Running));
    drop(h);
    scratch.finish();
}
