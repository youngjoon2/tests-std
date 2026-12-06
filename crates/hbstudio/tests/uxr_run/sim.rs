//! ACC-7.30, the simulation: Ctrl+F5 and F5 start the active test file at once, without the run
//! settings, and F5 continues the debug run it started. The real engine runs under the bounded
//! supervisor, as `fx_replay::run` does.
use super::*;
use crate::fx_start::{Events, ended};
use hbs_runs::{DebugState, Known, Phase, RunScope, RunTarget, RunsEvent};
use hbs_station::StationEvent;
use std::time::Duration;

const SCRIPT: &str = "import '../commands/power.hbt'\nuses supply main\nuses relay ign\n\ntest Group debug\n  call power_up psu=main sw=ign limit=2A\n  main.off\n  ign.open\n";

/// The line the debug run halts at, at its first halt. Fails on a run that ends first; the
/// ended run `before` is not it.
async fn halted_at(events: &Events<RunsEvent>, before: hbs_runs::RunId) -> Option<u32> {
    loop {
        match events.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = s.current.as_ref().filter(|run| run.id != before) {
                    assert_ne!(run.phase, Phase::Ended, "ended early: {:?}", run.outcome);
                    if let Some(d) = &run.debug
                        && d.state == Known::Known(DebugState::AtBreakpoint)
                    {
                        return d.step.as_ref().map(|s| s.line);
                    }
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("debug control: {detail:?}"),
            _ => {}
        }
    }
}

/// With `ecu_a` and the simulation target chosen and a breakpoint on line 7: Ctrl+F5 opens no
/// run settings and runs the whole file without debugging (the breakpoint does not halt it; the
/// run ends finished); F5 then opens no run settings either and starts a debug run of the file,
/// which halts at the breakpoint, and F5 continues it to its end. Catches a direct start that
/// still opens the modal, a Ctrl+F5 that debugs, an F5 that runs without debugging, and an F5
/// that starts a second run instead of continuing the halted one; and the run panel head's
/// [실행] and [디버그] given the other's debug choice (fix round 2, F5).
#[gpui::test]
async fn ctrl_f5_runs_and_f5_debugs_the_file_without_the_settings(cx: &mut TestAppContext) {
    if hbs_testkit::supervise_alone(
        "uxr_run::sim::ctrl_f5_runs_and_f5_debugs_the_file_without_the_settings",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-run-sim");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(hand::TEST_PATH), SCRIPT.as_bytes());
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = boot(&mut h, &scratch);
    choose_dut(&mut h);
    let target = h.read(|a, cx| a.models().context().read(cx).snapshot().target);
    assert_eq!(target, Some(Target::Simulation));
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_start(&text, 7));
    editor::press(&mut h, "f9");
    h.settle();
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run_events = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "ctrl-f5");
    assert_eq!(settings_debug(&h), None, "Ctrl+F5 opened the run settings");
    let run = ended(&mut h, &run_events, &session, 1).await.remove(0);
    let outcome = run.outcome.as_ref().unwrap();
    assert_eq!(outcome.cause, hbs_runs::EndCause::Finished, "{outcome:?}");
    assert_eq!(run.request.scope, RunScope::File);
    assert_eq!(run.request.target, RunTarget::Simulated);
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "f5");
    assert_eq!(settings_debug(&h), None, "F5 opened the run settings");
    assert_eq!(halted_at(&run_events, run.id).await, Some(7));
    h.settle();
    let halted = h.read(|a, cx| {
        a.models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .map(|r| r.id)
    });
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "f5");
    let second = ended_after(&mut h, &run_events, &session, run.id).await;
    assert_eq!(Some(second.id), halted, "F5 continued the halted run");
    // The head's entries (fix round 2, F5): [실행] runs without debugging to the end, [디버그]
    // debugs and halts at the breakpoint.
    entry(&mut h, false);
    assert_eq!(settings_debug(&h), None, "[실행] opened the run settings");
    let third = ended_after(&mut h, &run_events, &session, second.id).await;
    assert_eq!(
        third.outcome.as_ref().map(|o| o.cause.clone()),
        Some(hbs_runs::EndCause::Finished)
    );
    entry(&mut h, true);
    assert_eq!(settings_debug(&h), None, "[디버그] opened the run settings");
    assert_eq!(halted_at(&run_events, third.id).await, Some(7));
    h.settle();
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "f5");
    let fourth = ended_after(&mut h, &run_events, &session, third.id).await;
    assert_ne!(fourth.id, third.id);
    drop(h);
    scratch.finish();
}

/// The next run other than `before` that ends, then the session's exit.
async fn ended_after(
    h: &mut AppHarness,
    runs: &Events<RunsEvent>,
    session: &Events<StationEvent>,
    before: hbs_runs::RunId,
) -> std::sync::Arc<hbs_runs::RunView> {
    let run = loop {
        match runs.next().await {
            RunsEvent::Changed(s) => {
                if let Some(run) = s.current.as_ref()
                    && run.id != before
                    && run.phase == Phase::Ended
                {
                    break run.clone();
                }
            }
            RunsEvent::ControlError { detail, .. } => panic!("control during run: {detail:?}"),
            _ => {}
        }
    };
    loop {
        if let StationEvent::Changed(s) = session.next().await
            && let hbs_station::SessionState::Ended(_) = &s.session
        {
            break;
        }
    }
    h.settle();
    run
}

/// The bottom region's open state and active panel, as the shell holds them.
fn bottom(h: &AppHarness) -> (bool, Option<String>) {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        let state = shell.read(cx).state();
        let region = &state.regions[hbs_shell::Region::Bottom.index()];
        (
            region.open,
            region.active_panel.as_deref().map(str::to_owned),
        )
    })
}

/// Whether the source view of `doc` has the focus.
fn editor_focused(h: &mut AppHarness, doc: DocumentId) -> bool {
    use gpui::Focusable;
    let view = editor::view(h, doc);
    h.main_window()
        .update(|window, cx| view.read(cx).focus_handle(cx).is_focused(window))
}

/// ACC-7.36, the flow after a run. A run of `pair_a.hbt` with `ecu_a` that passes changes no
/// panel (the run panel a start brings forward stays); the same file with `ecu_b` (its 24 V
/// rail fails `Supply on`) brings the results forward and the editor keeps the focus. Alt+F8 in the editor then selects the failure's row in the
/// results with the focus still in the editor. Catches results that never come forward, results
/// that come forward after a clean run too, a focus taken from the editor, and a failure key
/// that works only in the results panel.
#[gpui::test]
async fn only_an_unclean_end_brings_the_results_forward_and_alt_f8_selects_the_failure(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise_alone(
        "uxr_run::sim::only_an_unclean_end_brings_the_results_forward_and_alt_f8_selects_the_failure",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-run-results");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = editor::open(&mut h, &scratch, "tests/pair_a.hbt", NavTarget::Start);
    choose_dut(&mut h);
    let (runs, station) = h.read(|a, _| {
        (
            a.models().runs().unwrap().clone(),
            a.models().station().unwrap().clone(),
        )
    });
    let run_events = Events::<RunsEvent>::watch(&mut h, &runs);
    let session = Events::<StationEvent>::watch(&mut h, &station);
    let run_panel = Some(hbstudio::PANEL_RUN.to_owned());
    // A clean end: the run panel the start brought forward stays.
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "ctrl-f5");
    let clean = ended(&mut h, &run_events, &session, 1).await.remove(0);
    assert!(!hbs_view_run::ended_unclean(
        clean.outcome.as_deref().unwrap()
    ));
    assert_eq!(
        bottom(&h),
        (true, run_panel.clone()),
        "a clean end changed the panel"
    );
    // An unclean end: `ecu_b`.
    let context = h.read(|a, _| a.models().context().clone());
    let ecu_b: std::sync::Arc<std::path::Path> =
        std::sync::Arc::from(scratch.project_path("duts/ecu_b.dut.toml").as_path());
    h.cx.update(|cx| {
        context.update(cx, |c, cx| {
            let now = c.snapshot();
            c.set(Some(ecu_b.clone()), now.bench.clone(), now.target, cx)
        })
    });
    h.settle();
    editor::focus_view(&mut h, doc);
    editor::press(&mut h, "ctrl-f5");
    let failed = ended_after(&mut h, &run_events, &session, clean.id).await;
    assert!(hbs_view_run::ended_unclean(
        failed.outcome.as_deref().unwrap()
    ));
    assert_eq!(
        bottom(&h),
        (true, Some(hbstudio::PANEL_RESULTS.to_owned())),
        "the results came forward"
    );
    assert!(
        editor_focused(&mut h, doc),
        "the focus stayed in the editor"
    );
    // Alt+F8 with the focus in the editor: the failure's row is selected.
    editor::press(&mut h, "alt-f8");
    h.main_window().draw();
    h.settle();
    let results = h.read(|a, _| a.results_view().unwrap());
    let selected: Vec<String> = h.cx.read(|cx| {
        results
            .read(cx)
            .frame()
            .visible_rows
            .iter()
            .filter(|row| row.selected)
            .filter_map(|row| row.label.as_deref().map(str::to_owned))
            .collect()
    });
    assert!(
        selected.iter().any(|label| label.contains("Supply on")),
        "{selected:?}"
    );
    drop(h);
    scratch.finish();
}
