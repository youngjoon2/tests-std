//! Package FX-UI2c (FR judgment 96, 9) through the assembly. The views' own tests stand in
//! their crates; here is what only the assembled app shows: a refused pack or bench request
//! shows the host's reason in the window's language (FR-FNB-3, the screen part), from an
//! engine that answers with the reason as the engine of FX-CLI does (the replay peer).
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_station::{BenchRequest, PackOperation, SessionState, Station, StationEvent};
use hbs_view_packs::{PackConfirmation, PacksPanel, fixtures as form};
use hbs_workspace::Language;
use std::{fs, path::Path, time::Duration};

const SCRIPT: &str = include_str!("refusals.peer");

/// Asks the pack panel to inspect the chosen folder and returns the message it shows once the
/// engine refused.
async fn refused_inspection(h: &mut AppHarness, packs: &Entity<PacksPanel>) -> String {
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Inspect, cx)));
    packs
        .condition::<PackConfirmation>(&h.cx, |p, cx| {
            form::message(p, cx).is_some_and(|m| {
                m.starts_with("팩 작업 실패 · ") || m.starts_with("Pack operation failed · ")
            })
        })
        .await;
    h.read(|_, cx| {
        form::message(packs.read(cx), cx)
            .map(|m| m.to_string())
            .unwrap_or_default()
    })
}

/// FR-FNB-3: `팩 작업 실패 · {상세}` carries the host's reason in the window's language, and so
/// does the bench panel's fault line. Catches a refusal shown only as its code and the engine's
/// spelling (`… · 엔진 원문: bench_request_refused`) with the host's words lost, and the
/// reason in the other language.
#[gpui::test]
async fn a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "fx_ui2c::a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-ui2c-refusals");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT).unwrap();
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let (packs, bench, station) = h.read(|a, _| {
        (
            a.packs_panel().unwrap(),
            a.bench_panel().unwrap(),
            a.models().station().unwrap().clone(),
        )
    });
    h.main_window().update(|w, cx| {
        packs.update(cx, |p, cx| {
            form::choose(
                p,
                "C:/example/packs/example",
                "C:/example/runtime.exe",
                w,
                cx,
            )
        })
    });
    h.settle();
    let korean = refused_inspection(&mut h, &packs).await;
    assert!(
        korean.starts_with("팩 작업 실패 · ")
            && korean.ends_with(" · 이유 · EXAMPLE pack: 사용자 팩 자리 없음"),
        "{korean}"
    );
    assert!(!korean.contains("no user pack location"), "{korean}");
    crate::lang::set_language(&mut h, Language::English);
    let english = refused_inspection(&mut h, &packs).await;
    assert!(
        english.starts_with("Pack operation failed · ")
            && english.ends_with(" · Reason · EXAMPLE pack: no user pack location"),
        "{english}"
    );
    assert!(!english.contains("사용자 팩 자리 없음"), "{english}");
    // A refused bench request: the bench panel's fault line, in Korean again.
    crate::lang::set_language(&mut h, Language::Korean);
    let b = scratch.project_path("example.bench.toml");
    let d = scratch.project_path("duts/ecu_a.dut.toml");
    let files =
        Station::bench_files((&b, &"b".repeat(64)), None, &[(&d, &"a".repeat(64))]).unwrap();
    station
        .update(&mut h.cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    station
        .condition::<StationEvent>(&h.cx, |s, _| s.snapshot().bench.error.is_some())
        .await;
    h.settle();
    let detail = h.read(|_, cx| bench.read(cx).detail().map(str::to_owned));
    let detail = detail.unwrap_or_else(|| panic!("the bench panel shows no fault"));
    assert!(
        detail.ends_with(" · 이유 · EXAMPLE 벤치: PC 저장소가 요청을 거부함"),
        "{detail}"
    );
    assert!(!detail.contains("the PC store refused"), "{detail}");
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
    let sent = journal
        .lines()
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .count();
    assert_eq!(sent, 2, "{journal}");
    drop(h);
    scratch.finish();
}
