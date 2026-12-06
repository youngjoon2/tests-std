//! Package UXR-FIN2 with the real engine on a simulation (no device is opened: a bench target is
//! chosen in the workspace without a connection, and a bench connection is a published snapshot
//! of the station model, no engine session of a bench): the failed tests of a run of several DUT
//! profiles run again, each profile with its own (contract change UXR-C2's [요구]), and never on
//! the bench; a direct start whose bench connection or run inputs moved while it was prepared
//! ends with no start request (`ux.md` 7 「준비 중의 바뀜」).
use super::*;
use crate::fx_start::{Events, confirm, ended, listed, settings, update, watch};
use hbs_runs::RunScope;
use hbs_view_run::RunPanelEvent;
use std::sync::Arc;
use std::time::Duration;

const PAIR_A: &str = "tests/pair_a.hbt";
const ECU_A: &str = "duts/ecu_a.dut.toml";
const ECU_B: &str = "duts/ecu_b.dut.toml";
const RERUN_FAILED: &str = "hbstudio.run.rerun_failed";

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise_alone(
        name,
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
}

/// The notices of the log, oldest first.
fn notices(h: &AppHarness) -> Vec<String> {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(notice, _)| notice.text.to_string())
            .collect()
    })
}

/// The workspace's DUT profile.
fn dut(h: &AppHarness) -> Option<Arc<std::path::Path>> {
    h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone())
}

/// The id of the current run, if any.
fn current_run(h: &AppHarness) -> Option<hbs_runs::RunId> {
    h.read(|a, cx| {
        a.models()
            .runs()
            .and_then(|runs| runs.read(cx).snapshot().current.as_ref().map(|run| run.id))
    })
}

/// Contract change UXR-C2's [요구] (`ux.md` 7 「실패한 것만 다시 실행」, package UXR-FIN2): after a
/// run of `ecu_a` and `ecu_b` where only `ecu_b`'s `Supply on` fails (its rail is 24 V), the
/// command runs again `ecu_b` alone with that test alone, says its line under the profile's
/// name, and leaves the workspace's DUT profile as it was. Before, with the workspace's target the
/// bench, it is off with `벤치 실행은 DUT 프로필 하나로 돈다`: no run starts and no bench rerun
/// confirmation opens, by the command nor by the run panel's own path. Catches a profile whose
/// record holds nothing to run again run anyway, a test that passed run again, the profile of
/// the series left chosen, and a run of several profiles started on the bench.
#[gpui::test]
async fn the_failed_tests_of_several_profiles_run_again_each_with_its_profile(
    cx: &mut TestAppContext,
) {
    if supervised(
        "uxr_fin2::engine::the_failed_tests_of_several_profiles_run_again_each_with_its_profile",
    ) {
        return;
    }
    let scratch = ScratchApp::new("uxr-fin2-profiles");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = crate::fx_start::launch(cx, &scratch, PAIR_A);
    let (ecu_a, ecu_b) = (listed(&scratch, ECU_A), listed(&scratch, ECU_B));
    let view = settings(&mut h);
    update(&mut h, &view, |v, cx| {
        v.select_duts(vec![ecu_a.clone(), ecu_b.clone()], cx)
    })
    .unwrap();
    update(&mut h, &view, |v, cx| v.select_scope(RunScope::File, cx)).unwrap();
    let (runs, session) = watch(&mut h);
    confirm(&mut h, &view);
    let first = ended(&mut h, &runs, &session, 2).await;
    assert_eq!(first[1].request.profile_chain[0].path, ecu_b);
    assert_eq!(
        dut(&h),
        Some(ecu_a.clone()),
        "the series ends on its first profile"
    );

    // The bench: off with its reason; neither the command nor the panel's path starts anything.
    let context = h.read(|a, _| a.models().context().clone());
    h.cx.update(|cx| {
        context.update(cx, |c, cx| {
            let now = c.snapshot();
            c.set(
                now.dut.clone(),
                now.bench.clone(),
                Some(hbs_workspace::Target::Bench),
                cx,
            )
        })
    });
    h.settle();
    let shell = editor::shell(&h);
    let refusal = h.cx.read(|cx| {
        shell
            .read(cx)
            .command_refusal(RERUN_FAILED, hbs_ui::UiLanguage::Korean, cx)
            .map(|reason| reason.to_string())
    });
    assert_eq!(
        refusal.as_deref(),
        Some("벤치 실행은 DUT 프로필 하나로 돈다")
    );
    let before = current_run(&h);
    let panel = h.read(|a, _| a.run_panel().unwrap());
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = asked.clone();
    let _asked = h.cx.update(|cx| {
        cx.subscribe(&panel, move |_, event: &RunPanelEvent, _| {
            if matches!(event, RunPanelEvent::BenchRerun(_)) {
                seen.set(seen.get() + 1);
            }
        })
    });
    let ran = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(RERUN_FAILED, w, cx)));
    assert!(ran.is_err(), "{ran:?}");
    let refused = h.cx.update(|cx| {
        panel.update(cx, |p, cx| {
            p.rerun_failed_series(
                vec![(ecu_b.clone(), Arc::from([Arc::<str>::from("Supply on")]))],
                cx,
            )
        })
    });
    assert_eq!(
        refused.map_err(|e| e.text(hbs_ui::UiLanguage::Korean)),
        Err("쓸 수 없음(벤치 실행은 DUT 프로필 하나로 돈다)".to_owned())
    );
    h.settle();
    assert_eq!(current_run(&h), before, "no run started");
    assert_eq!(asked.get(), 0, "no bench rerun confirmation");
    // Back to the simulation: the command runs.
    h.cx.update(|cx| {
        context.update(cx, |c, cx| {
            let now = c.snapshot();
            c.set(
                now.dut.clone(),
                now.bench.clone(),
                Some(hbs_workspace::Target::Simulation),
                cx,
            )
        })
    });
    h.settle();
    editor::run_title(&mut h, "실행: 실패한 것만 다시 실행");
    h.settle();
    let run = ended_after(&runs, &first).await;
    let _ = ended(&mut h, &runs, &session, 0).await;
    assert_eq!(run.request.profile_chain[0].path, ecu_b, "ecu_b alone");
    assert_eq!(
        run.request.scope,
        RunScope::Tests(Arc::from([Arc::<str>::from("Supply on")])),
        "its failed test alone"
    );
    let series = h
        .read(|a, cx| {
            a.models()
                .runs()
                .unwrap()
                .read(cx)
                .snapshot()
                .series
                .clone()
        })
        .unwrap_or_else(|| panic!("no series"));
    assert_eq!(&*series.profiles, std::slice::from_ref(&ecu_b));
    assert!(
        notices(&h)
            .iter()
            .any(|n| n.starts_with("ecu_b.dut.toml · 다시 돌릴 테스트 1개 · 실패 1")),
        "{:?}",
        notices(&h)
    );
    assert!(
        !notices(&h)
            .iter()
            .any(|n| n.starts_with("ecu_a.dut.toml ·")),
        "ecu_a has nothing to run again"
    );
    assert_eq!(dut(&h), Some(ecu_a.clone()), "the person's profile again");

    drop(h);
    scratch.finish();
}

/// The next run that ends and is none of `before`.
async fn ended_after(
    runs: &Events<hbs_runs::RunsEvent>,
    before: &[Arc<hbs_runs::RunView>],
) -> Arc<hbs_runs::RunView> {
    loop {
        if let hbs_runs::RunsEvent::Changed(snapshot) = runs.next().await
            && let Some(run) = snapshot.current.as_ref()
            && run.phase == hbs_runs::Phase::Ended
            && !before.iter().any(|seen| seen.id == run.id)
        {
            return run.clone();
        }
    }
}

/// The run panel's next notice (its message line's words, in Korean).
async fn panel_notice(events: &Events<RunPanelEvent>) -> String {
    loop {
        if let RunPanelEvent::Notice(words) = events.next().await {
            return words.korean.clone();
        }
    }
}

/// `ux.md` 7 「준비 중의 바뀜」 (judgment UXR-W 「UXR-RUN」, the safety rule): a direct start whose
/// bench connection or run inputs moved while its session started ends with no start request
/// and says why: `직행 시작이 시작 요청 없이 끝남 · 벤치 연결이 바뀜`, `… · 실행 입력이 바뀜`. No run
/// starts and the edit stays unsaved. Catches the check of the bench connection taken away
/// (the start would go to a session with a bench connected), and a start whose request would
/// name inputs the person changed meanwhile.
#[gpui::test]
async fn a_direct_start_whose_bench_or_inputs_moved_ends_with_no_request(cx: &mut TestAppContext) {
    if supervised(
        "uxr_fin2::engine::a_direct_start_whose_bench_or_inputs_moved_ends_with_no_request",
    ) {
        return;
    }
    let scratch = ScratchApp::new("uxr-fin2-moved");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    choose_dut(&mut h);
    let panel = panel(&h);
    let notices = Events::<RunPanelEvent>::watch(&mut h, &panel);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let file = editor::snapshot(&h, doc).path.clone();
    let documents = h.read(|a, _| a.models().documents().clone());

    // The bench: a connection appears while the session starts.
    let started = h.cx.update(|cx| {
        let started = panel.update(cx, |p, cx| p.start_direct(file.clone(), None, false, cx));
        station.update(cx, |st, cx| {
            let mut snapshot = (*st.snapshot()).clone();
            snapshot.bench.connection = Some(9);
            hbs_station::fixtures::publish(st, snapshot, cx)
        });
        started
    });
    assert!(started.is_ok(), "{started:?}");
    assert_eq!(
        panel_notice(&notices).await,
        "직행 시작이 시작 요청 없이 끝남 · 벤치 연결이 바뀜"
    );
    h.settle();
    assert_eq!(current_run(&h), None, "no run started");
    // The fake connection goes, and with it what the session's end made of it.
    h.cx.update(|cx| {
        station.update(cx, |st, cx| {
            let mut snapshot = (*st.snapshot()).clone();
            snapshot.bench.connection = None;
            snapshot.bench.pending = None;
            snapshot.bench.stale = false;
            hbs_station::fixtures::publish(st, snapshot, cx)
        })
    });
    h.settle();

    // The inputs: the test file is edited while the session starts.
    let started = h.cx.update(|cx| {
        let started = panel.update(cx, |p, cx| p.start_direct(file.clone(), None, false, cx));
        documents.update(cx, |d, cx| {
            let s = d.snapshot(doc).unwrap();
            let end = s.text.as_bytes().len();
            d.edit(
                doc,
                s.revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange { start: end, end },
                    text: "\n".to_owned(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
            .unwrap();
        });
        started
    });
    assert!(started.is_ok(), "{started:?}");
    assert_eq!(
        panel_notice(&notices).await,
        "직행 시작이 시작 요청 없이 끝남 · 실행 입력이 바뀜"
    );
    h.settle();
    assert_eq!(current_run(&h), None, "no run started");
    assert!(editor::snapshot(&h, doc).dirty, "the edit is not saved");

    drop(h);
    scratch.finish();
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

/// Why `실행: 실패한 것만 다시 실행` cannot run now, in Korean; `None` while it can.
fn rerun_failed_refusal(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        shell
            .read(cx)
            .command_refusal(RERUN_FAILED, hbs_ui::UiLanguage::Korean, cx)
            .map(|reason| reason.to_string())
    })
}

/// Contract tidy UXR-C3 6 (the branches with no test). On a simulation, `실행: 커서의 테스트 실행`
/// in `pair_b.hbt`'s first test runs that test alone (its record holds no other); with the run
/// panel moved to the right and the bottom area closed, that run's unclean end (the test fails)
/// opens the bottom area with the results in front (`ux.md` 7 「실행이 끝난 뒤」). The app's
/// judgment of `실행: 실패한 것만 다시 실행` follows the record: `기록 없음` before any run, on with
/// a failed test, `다시 돌릴 테스트 없음` after a clean run of `pair_a.hbt`. Catches a direct start
/// of one test that runs the whole file, a closed area the results do not open, and a judgment
/// that does not read the last record.
#[gpui::test]
async fn one_test_runs_alone_and_its_unclean_end_opens_the_closed_bottom(cx: &mut TestAppContext) {
    if supervised(
        "uxr_fin2::engine::one_test_runs_alone_and_its_unclean_end_opens_the_closed_bottom",
    ) {
        return;
    }
    let scratch = ScratchApp::new("uxr-fin2-one-test");
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'
",
    );
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.keep_lease();
    h.pulse();
    let doc = editor::open(&mut h, &scratch, "tests/pair_b.hbt", NavTarget::Start);
    choose_dut(&mut h);
    assert_eq!(rerun_failed_refusal(&h).as_deref(), Some("기록 없음"));
    let (runs, session) = watch(&mut h);
    // The run panel on the right, the bottom area closed.
    let shell = editor::shell(&h);
    h.main_window().update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.move_panel(hbstudio::PANEL_RUN, hbs_shell::Region::Right, w, cx)
                .unwrap();
            s.set_open(hbs_shell::Region::Bottom, false, w, cx);
        })
    });
    h.settle();
    assert!(!bottom(&h).0, "the bottom area is closed");
    // The caret in the first test, `Ignition still open`, which fails with `ecu_a`.
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_end(&text, 13));
    h.settle();
    editor::run_title(&mut h, "실행: 커서의 테스트 실행");
    h.settle();
    let run = ended_after(&runs, &[]).await;
    let _ = ended(&mut h, &runs, &session, 0).await;
    assert_eq!(
        run.request.scope,
        RunScope::Test(Arc::from("Ignition still open"))
    );
    let results = run
        .outcome
        .as_ref()
        .and_then(|outcome| outcome.results.as_ref().ok())
        .unwrap_or_else(|| panic!("the run's record"));
    let titles: Vec<String> = hbs_runs::tests_of(results)
        .iter()
        .map(|test| test.title.to_string())
        .collect();
    assert_eq!(titles, ["Ignition still open"], "that test alone");
    assert_eq!(
        bottom(&h),
        (true, Some(hbstudio::PANEL_RESULTS.to_owned())),
        "the closed bottom area opened with the results"
    );
    assert_eq!(rerun_failed_refusal(&h), None, "a failed test to run again");

    // A clean run of `pair_a.hbt`: nothing to run again.
    let pair_a = editor::open(&mut h, &scratch, PAIR_A, NavTarget::Start);
    editor::focus_view(&mut h, pair_a);
    editor::press(&mut h, "ctrl-f5");
    h.settle();
    let clean = ended_after(&runs, &[run]).await;
    let _ = ended(&mut h, &runs, &session, 0).await;
    assert!(!hbs_view_run::ended_unclean(
        clean.outcome.as_deref().unwrap()
    ));
    assert_eq!(
        rerun_failed_refusal(&h).as_deref(),
        Some("다시 돌릴 테스트 없음")
    );
    drop(h);
    scratch.finish();
}

/// Chooses the example's DUT profile `ecu_a` from the palette, as a person does.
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
    crate::start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
    assert!(dut(h).is_some(), "the DUT profile was chosen");
}
