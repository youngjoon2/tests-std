//! Package UXR-W3O (contract change UXR-C4, ADR 0072 decision 4, `ux.md` 2.4; ACC-7.50) in the
//! app: the pack manager on an engine that answers as the hand transcript
//! `fixtures/s16/control/pack-flow.transcript` and the reports of `pack-flow.lines` (the replay
//! peer, no real engine, no driver, no device, no PC store). The engine's own test, its record
//! and its grants are tested in `hbs_cli`; the panel's states without an engine in
//! `hbs_view_packs`.

use crate::lang::{painted, set_language};
use crate::scenario::{self as editor, run_title};
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_station::{PackOperation, SessionState, StationEvent};
use hbs_view_packs::{PackConfirmation, PacksPanel, fixtures as form};
use hbs_workspace::{Language, PackPlaceInputs, StoreRoot};
use hbstudio::EnginePlace;
use std::{fs, path::Path, sync::Arc, time::Duration};

const PEER: &str = include_str!("pack-flow.peer");
const HAND: &str = include_str!("../../../../fixtures/s16/control/pack-flow.transcript");
const LINES: &str = include_str!("../../../../fixtures/s16/control/pack-flow.lines");
const PACK: &str = "example.scpi_supply";

/// The scratch project with the template pack in its pack place, so that the pack manager's list
/// has its row; the pack's folder.
fn project(scratch: &ScratchApp) -> std::path::PathBuf {
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.project_path("hbstudio.toml"),
        b"schema = 1\n\n[type]\nsupply = 1\n",
    );
    let folder = scratch.project_path(&format!(".hbstudio/packs/{PACK}"));
    for (name, bytes) in [
        (
            "pack.toml",
            include_bytes!("../../../../templates/scpi_supply/pack.toml").as_slice(),
        ),
        (
            "supply.driver.toml",
            include_bytes!("../../../../templates/scpi_supply/supply.driver.toml").as_slice(),
        ),
    ] {
        scratch.write(&folder.join(name), bytes);
    }
    folder
}
fn places(scratch: &ScratchApp) -> PackPlaceInputs {
    PackPlaceInputs::new(Arc::from(
        hbs_workspace::fixtures::product_place().as_path(),
    ))
    .with_trust_root(StoreRoot::new(scratch.root().join("station")))
}
/// The project opened, and the pack's row chosen in the pack manager on screen.
async fn choose_pack(h: &mut AppHarness, scratch: &ScratchApp) -> Entity<PacksPanel> {
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let packs = h.read(|a, _| a.packs_panel().unwrap());
    run_title(h, "팩: 관리자 열기");
    packs
        .condition::<PackConfirmation>(&h.cx, |p, _| {
            form::rows(p).iter().any(|row| row.starts_with(PACK))
        })
        .await;
    h.settle();
    h.cx.update(|cx| packs.update(cx, |p, cx| form::select(p, PACK, cx)));
    h.settle();
    packs
}
/// Another folder left in the install dialog's field, as a person types or browses it there.
fn type_other(h: &mut AppHarness, packs: &Entity<PacksPanel>, folder: &str) {
    let mut main = h.main_window();
    main.update(|w, cx| packs.update(cx, |p, cx| form::choose(p, folder, "", w, cx)));
    drop(main);
    h.settle();
}
fn inspect_chosen(h: &mut AppHarness, packs: &Entity<PacksPanel>) {
    h.cx.update(|cx| packs.update(cx, form::inspect_chosen));
}

/// The peer's script: each `@EXCHANGE <hand id> <n>` is that request and answer of the hand
/// transcript as this session's `rpc:<n>`, each `@REPORT_<i>@` the i-th taken report of the hand
/// lines, and the example project and its pack are the scratch ones.
fn script(project: &Path, pack: &Path) -> String {
    let taken: Vec<&str> = {
        let mut kind = "";
        LINES
            .lines()
            .skip(1)
            .filter(|line| match line.strip_prefix("# ") {
                Some(comment) => {
                    kind = comment;
                    false
                }
                None => kind.starts_with("taken"),
            })
            .collect()
    };
    let mut out = String::new();
    for line in PEER.lines() {
        match line.strip_prefix("@EXCHANGE ") {
            Some(ids) => {
                let (hand, session) = ids.split_once(' ').unwrap();
                let written = format!(":{hand},");
                let lines: Vec<&str> = HAND
                    .lines()
                    .filter(|l| l.find(":").is_some_and(|at| l[at..].starts_with(&written)))
                    .collect();
                assert_eq!(lines.len(), 2, "{line}");
                for l in lines {
                    out.push_str(&l.replacen(&written, &format!(":\"rpc:{session}\","), 1));
                    out.push('\n');
                }
            }
            None => {
                let mut line = line.to_owned();
                for (i, report) in taken.iter().enumerate() {
                    line = line.replace(&format!("@REPORT_{i}@"), report);
                }
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    // A path in the form of a JSON string's text.
    let json = |path: &Path| path.display().to_string().replace('\\', "\\\\");
    out.replace(
        &format!("C:/example/project/.hbstudio/packs/{PACK}"),
        &json(pack),
    )
    .replace("C:/example/project", &json(project))
}

fn overlay(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(ShellOverlay::Prompt { id }) => Some(format!("prompt {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

/// The `pack.manage` lines the engine received so far.
fn pack_requests(program: &Path) -> Vec<String> {
    fs::read_to_string(hbs_testkit::peer::journal_path(program))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .map(str::to_owned)
        .collect()
}

fn details(h: &AppHarness, packs: &Entity<PacksPanel>) -> Vec<String> {
    h.read(|_, cx| {
        form::details(packs.read(cx))
            .iter()
            .map(|l| l.to_string())
            .collect()
    })
}
fn message(h: &AppHarness, packs: &Entity<PacksPanel>) -> String {
    h.read(|_, cx| {
        form::message(packs.read(cx), cx)
            .unwrap_or_default()
            .to_string()
    })
}

/// The detail lines from the heading `heading` to its group's `n`-th line.
fn group(lines: &[String], heading: &str, n: usize) -> Vec<String> {
    let at = lines
        .iter()
        .position(|l| l == heading)
        .unwrap_or_else(|| panic!("no {heading}: {lines:?}"));
    lines[at + 1..at + 1 + n].to_vec()
}

async fn until_details(h: &mut AppHarness, packs: &Entity<PacksPanel>, line: &str) {
    packs
        .condition::<PackConfirmation>(&h.cx, |p, _| form::details(p).iter().any(|l| l == line))
        .await;
    h.settle();
}

/// ACC-7.50 through the assembly, in its order.
///
/// - [Allow] on a pack nothing inspected sends the inspection alone; its answer shown, the id
///   field has the focus. With the id typed, [Allow again] opens the shell's question and Escape
///   sends nothing: no allow reaches the engine without both confirmations. At the end, typed
///   and confirmed, it does.
/// - A pack changed since it was allowed lists each changed file (modified, added, removed) with
///   its digests, in both languages; the same pack with a grant without file digests says
///   unknown; an unknown change and files past the bound are said as such.
/// - `팩: 고른 팩의 적합성 시험` sends the test of the shown pin; the passed and the failed result
///   both say `실장비 검증 아님` with their verdict; the failure says the vector, the step, the
///   cause and the bytes sent and received; failures past the bound and an unknown verdict are
///   said as such.
///
/// - All of it is the pack's chosen in the list, with another folder left in the install
///   dialog's field (fix round 1, F1), and a test whose pack is no longer shown when its answer
///   comes shows no result, only its message (F4).
///
/// Catches a request of the folder left in the dialog instead of the chosen pack's, a result
/// drawn over another choice, an allow sent by the inspection's answer or without the question, changed files lost
/// or drawn as "none" when unknown, a passed test without the fixed words, a failure that loses
/// its bytes or its cause, and a request other than the hand transcript's.
#[gpui::test]
async fn a_pack_is_inspected_allowed_and_tested_as_the_hand_transcript_says(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "uxr_w3o::a_pack_is_inspected_allowed_and_tested_as_the_hand_transcript_says",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-w3o-packs");
    let folder = project(&scratch);
    let install = scratch.root().join("install");
    let program = install.join("hbs.exe");
    fs::create_dir_all(&install).unwrap();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    let script = script(scratch.project_root(), &folder);
    fs::write(hbs_testkit::peer::script_path(&program), &script).unwrap();
    let expected: Vec<String> = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .map(str::to_owned)
        .collect();
    assert_eq!(expected.len(), 12);
    let inputs = scratch
        .inputs()
        .with_pack_places(places(&scratch))
        .with_engine(EnginePlace::new(program.clone()).unwrap());
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    const TEST: &str = "팩: 고른 팩의 적합성 시험";
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, TEST).as_deref(),
        Some("쓸 수 없음(고른 팩 없음)")
    );
    let packs = choose_pack(&mut h, &scratch).await;
    // What the install dialog's field holds is no hindrance and no subject.
    type_other(&mut h, &packs, "relative/other");
    assert!(pack_requests(&program).is_empty());

    // [Allow] with no inspection: the inspection goes, and nothing else by its answer.
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Enable, cx)));
    until_details(&mut h, &packs, "허용 뒤 바뀐 것").await;
    assert_eq!(pack_requests(&program), expected[..1]);
    assert_eq!(overlay(&h), None);
    assert_eq!(
        message(&h, &packs),
        format!("허용하려면 팩 id를 그대로 입력: {PACK}")
    );
    let mut main = h.main_window();
    assert!(
        main.update(|w, cx| form::identity_focused(packs.read(cx), w, cx)),
        "the id field has the focus"
    );
    drop(main);
    let digest = |letter: &str| format!("sha256:{}", letter.repeat(64));
    let (d4, d5, d7, d8, d9, da) = (
        digest("4"),
        digest("5"),
        digest("7"),
        digest("8"),
        digest("9"),
        digest("a"),
    );
    assert_eq!(
        group(&details(&h, &packs), "허용 뒤 바뀐 것", 5),
        [
            format!("팩 다이제스트 · 허용 때 {d4} · 지금 {d7}"),
            format!("pack.toml · 바뀜 · 허용 때 {d5} · 지금 {d8}"),
            format!("ranges.csv · 더해짐 · 지금 {d9}"),
            format!("old.driver.toml · 없어짐 · 허용 때 {da}"),
            format!("다시 허용하려면 팩 id를 그대로 입력: {PACK}"),
        ]
    );
    set_language(&mut h, Language::English);
    until_details(&mut h, &packs, "Changed since allowed").await;
    assert_eq!(
        group(&details(&h, &packs), "Changed since allowed", 5),
        [
            format!("Pack digest · When allowed {d4} · Now {d7}"),
            format!("pack.toml · Modified · When allowed {d5} · Now {d8}"),
            format!("ranges.csv · Added · Now {d9}"),
            format!("old.driver.toml · Removed · When allowed {da}"),
            format!("To allow again, type the pack id as shown: {PACK}"),
        ]
    );
    set_language(&mut h, Language::Korean);
    until_details(&mut h, &packs, "허용 뒤 바뀐 것").await;

    // The id typed, [Allow again…] asks the shell's question with the count of changed files;
    // Escape sends nothing.
    let mut main = h.main_window();
    main.update(|w, cx| packs.update(cx, |p, cx| form::identity(p, PACK, w, cx)));
    drop(main);
    h.settle();
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Enable, cx)));
    h.settle();
    assert!(
        overlay(&h).is_some_and(|o| o.starts_with("prompt hbstudio.pack.")),
        "{:?}",
        overlay(&h)
    );
    let spec = h.cx.read(|cx| {
        editor::shell(&h)
            .read(cx)
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .clone()
    });
    assert_eq!((spec.initial(), spec.cancel()), (0, 0));
    assert!(
        spec.detail()
            .is_some_and(|d| d.lines().any(|l| l == "허용 뒤 바뀐 파일 · 3개")),
        "{:?}",
        spec.detail()
    );
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    assert_eq!(pack_requests(&program), expected[..1]);

    // The same pack with a grant of before: what changed is unknown, never none.
    let unknown = "바뀐 파일 · 알 수 없음(이 허용 기록에 파일별 다이제스트 없음)";
    let other = scratch.root().join("other").display().to_string();
    type_other(&mut h, &packs, &other);
    inspect_chosen(&mut h, &packs);
    until_details(&mut h, &packs, unknown).await;
    assert_eq!(pack_requests(&program), expected[..2]);
    assert_eq!(
        group(&details(&h, &packs), "허용 뒤 바뀐 것", 2),
        [
            format!("팩 다이제스트 · 허용 때 {d4} · 지금 {d7}"),
            unknown.to_owned(),
        ]
    );

    // The conformance test of the shown pin, passed: the fixed words stand with it.
    const NOT_REAL: &str = "실장비 검증 아님";
    run_title(&mut h, TEST);
    until_details(&mut h, &packs, "적합성 통과").await;
    assert_eq!(pack_requests(&program), expected[..3]);
    let lines = details(&h, &packs);
    assert_eq!(group(&lines, "적합성 시험", 2), [NOT_REAL, "적합성 통과"]);
    assert_eq!(
        message(&h, &packs),
        format!("적합성 시험 · {PACK} 0.2.0 · 적합성 통과 · {NOT_REAL}")
    );
    // The levels the test left, the note under its capability's.
    let base = format!("{PACK}.base · 자기 시뮬레이션과 일치");
    assert_eq!(
        group(&lines, &base, 1),
        ["제공 안 됨: 기술 파일에 kick 선언 없음"]
    );
    let mut main = h.main_window();
    main.draw();
    assert!(painted(&mut main, NOT_REAL));
    drop(main);

    // The pack no longer shown when the answer comes: its message, and no result drawn.
    let mut main = h.main_window();
    main.update(|w, cx| {
        packs.update(cx, |p, cx| {
            form::activate(p, PackOperation::Test, cx);
            form::choose(p, &other, "", w, cx);
            form::choose(p, "relative/other", "", w, cx);
        })
    });
    drop(main);
    let ended = format!("적합성 시험 · {PACK} 0.2.0 · 적합성 통과 · {NOT_REAL}");
    packs
        .condition::<PackConfirmation>(&h.cx, |p, cx| {
            form::message(p, cx).is_some_and(|m| m.as_ref() == ended) && form::report(p).is_none()
        })
        .await;
    h.settle();
    assert_eq!(pack_requests(&program), expected[..4]);
    assert!(h.read(|_, cx| form::report(packs.read(cx)).is_none()));
    assert!(
        details(&h, &packs).iter().all(|l| !l.contains("적합성")),
        "{:?}",
        details(&h, &packs)
    );

    // With no inspection shown the test of the chosen pack inspects it first, whatever the
    // dialog's field holds.
    type_other(&mut h, &packs, &other);
    // Failed: the fixed words, the vector, the step, the cause and the bytes, in both languages.
    run_title(&mut h, TEST);
    until_details(&mut h, &packs, "적합성 실패").await;
    assert_eq!(pack_requests(&program), expected[..6]);
    assert_eq!(
        group(&details(&h, &packs), "적합성 시험", 5),
        [
            NOT_REAL.to_owned(),
            "적합성 실패".to_owned(),
            format!(
                "{PACK} · supply@1 · base · 벡터 declared_base · 단계 3 · conformance_failed · 독립 쌍둥이와 다르다: 기대 value=12 V, 실제 value=11 V. 받은 바이트 31 31 0a"
            ),
            "보낸 바이트 4d4541533a564f4c543f0a".to_owned(),
            "받은 바이트 31310a".to_owned(),
        ]
    );
    assert_eq!(
        message(&h, &packs),
        format!("적합성 시험 · {PACK} 0.2.0 · 적합성 실패 · {NOT_REAL}")
    );
    set_language(&mut h, Language::English);
    until_details(&mut h, &packs, "Conformance failed").await;
    assert_eq!(
        group(&details(&h, &packs), "Conformance test", 5),
        [
            "Not verified on real equipment".to_owned(),
            "Conformance failed".to_owned(),
            format!(
                "{PACK} · supply@1 · base · vector declared_base · step 3 · conformance_failed · independent twin differs: expected value=12 V, actual value=11 V; received 31 31 0a"
            ),
            "Sent bytes 4d4541533a564f4c543f0a".to_owned(),
            "Received bytes 31310a".to_owned(),
        ]
    );
    set_language(&mut h, Language::Korean);

    // The shapes the transcript does not hold: an unknown change with files past the bound, the
    // count alone, failures past the bound without bytes, and an unknown verdict.
    for (heading, lines) in [
        (
            "허용 뒤 바뀐 것",
            vec![
                format!("팩 다이제스트 · 허용 때 {d4} · 지금 {d7}"),
                format!("pack.toml · 이 버전이 모르는 값 renamed · 허용 때 {d5} · 지금 {d8}"),
                "외 2개 파일".to_owned(),
            ],
        ),
        (
            "허용 뒤 바뀐 것",
            vec![
                format!("팩 다이제스트 · 허용 때 {d4} · 지금 {d7}"),
                "외 1개 파일".to_owned(),
            ],
        ),
        (
            "적합성 시험",
            vec![
                NOT_REAL.to_owned(),
                "적합성 실패".to_owned(),
                format!(
                    "{PACK} · supply@1 · safety_eof · 벡터 safe_eof_idle · 단계 0 · not_executed · 필수 벡터의 단계에 끝난 관찰이 없다"
                ),
                "외 3건".to_owned(),
            ],
        ),
        (
            "적합성 시험",
            vec![NOT_REAL.to_owned(), "이 버전이 모르는 값 partly".to_owned()],
        ),
    ] {
        inspect_chosen(&mut h, &packs);
        until_details(&mut h, &packs, lines.last().unwrap()).await;
        assert_eq!(
            group(&details(&h, &packs), heading, lines.len()),
            lines,
            "{heading}"
        );
    }
    assert_eq!(pack_requests(&program), expected[..10]);

    // Both confirmations: the allow goes, and the panel reads the allowed folder again.
    let mut main = h.main_window();
    main.update(|w, cx| packs.update(cx, |p, cx| form::identity(p, PACK, w, cx)));
    drop(main);
    h.settle();
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Enable, cx)));
    h.settle();
    assert!(overlay(&h).is_some(), "{}", message(&h, &packs));
    assert_eq!(pack_requests(&program), expected[..10]);
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    packs
        .condition::<PackConfirmation>(&h.cx, |_, _| pack_requests(&program).len() == 12)
        .await;
    assert_eq!(pack_requests(&program), expected);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station
        .condition::<StationEvent>(&h.cx, |s, _| s.ready_control().is_some())
        .await;
    h.settle();
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    drop(h);
    scratch.finish();
}

/// Fix round 1, F4: the pack manager learns of a run in progress from the runs model: the chosen
/// pack's conformance test is off while one is and on again after it. Catches the assembly that
/// no longer tells it (a test started beside a run).
#[gpui::test]
async fn a_run_in_progress_turns_the_conformance_test_off(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-w3o-run");
    project(&scratch);
    let inputs = scratch.inputs().with_pack_places(places(&scratch));
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    let _packs = choose_pack(&mut h, &scratch).await;
    const TEST: &str = "팩: 고른 팩의 적합성 시험";
    assert_eq!(crate::fx_ui3::palette::reason(&mut h, TEST), None);
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::running(), cx)
    });
    h.settle();
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, TEST).as_deref(),
        Some("쓸 수 없음(다른 실행이 진행 중임)")
    );
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, hbs_runs::fixtures::ended(), cx)
    });
    h.settle();
    assert_eq!(crate::fx_ui3::palette::reason(&mut h, TEST), None);
    drop(h);
    scratch.finish();
}
