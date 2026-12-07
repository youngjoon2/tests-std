//! Package UXR-W3I (contract change UXR-C4, ADR 0072 decision 1, `ux.md` 2.3 「무인 실행 허가의
//! 목록」; ACC-7.43) in the app: this PC's unattended permits on the shell's dialog layer from an
//! engine (the replay peer `permits.peer`, no real engine, no device, no PC store), and a
//! person's revoke behind the shell's question. The rows' words are tested in `hbs_view_bench`'s
//! `tests/permits`; the station's rules in `hbs_station`; the engine's revoke in `hbs_cli`.

use crate::scenario::{self as editor, run_title};
use crate::support::{AppHarness, ScratchApp};
use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_station::{SessionState, StationEvent};
use hbstudio::EnginePlace;
use std::{fs, path::Path, time::Duration};

const SCRIPT: &str = include_str!("permits.peer");

/// The overlay's dialog or prompt id, or what else it shows.
fn overlay(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(ShellOverlay::Dialog { id }) => Some(format!("dialog {}", id.as_str())),
        Some(ShellOverlay::Prompt { id }) => Some(format!("prompt {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

/// The `permit.manage` lines the engine received so far.
fn permit_requests(program: &Path) -> Vec<String> {
    fs::read_to_string(hbs_testkit::peer::journal_path(program))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains(hbs_station::ControlMethod::PermitManage.as_str()))
        .map(str::to_owned)
        .collect()
}

/// ACC-7.43 through the assembly. `벤치: 무인 실행 허가 목록` opens the list and starts the engine
/// session that reads it (`list`): two permits, the expired one too, with the read time. A row's
/// [Revoke] opens the shell's question with the row's line ([Cancel] first and on Escape);
/// Escape sends nothing and brings the list back as it was. Confirmed, the `revoke` goes with
/// that id and the answer's list replaces the rows. A revoke the engine refuses
/// (`permit_unknown`) keeps the row and says why. [Refresh] reads again: no permit is
/// `이 PC에 무인 실행 허가 없음`. No bench is connected or touched throughout. Catches a revoke
/// sent without the question or on [Cancel], a question whose first answer revokes, a row taken
/// off before the engine's answer, a refusal shown as revoked, and a list read by itself.
#[gpui::test]
async fn a_person_revokes_a_permit_from_the_list_behind_the_shells_question(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "uxr_w3i::a_person_revokes_a_permit_from_the_list_behind_the_shells_question",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-w3i-permits");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let program = scratch.root().join("install").join("hbs.exe");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    fs::write(hbs_testkit::peer::script_path(&program), SCRIPT).unwrap();
    let inputs = scratch
        .inputs()
        .with_engine(EnginePlace::new(program.clone()).unwrap());
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    assert!(permit_requests(&program).is_empty());

    run_title(&mut h, "벤치: 무인 실행 허가 목록");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.permits"));
    let list = h.read(|a, _| a.permit_list().unwrap());
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            s.snapshot().bench.pc_permits.listing.is_some()
        })
        .await;
    h.settle();
    assert_eq!(permit_requests(&program).len(), 1);
    assert_eq!(
        h.read(|_, cx| list.read(cx).header().to_owned()),
        "이 PC의 무인 실행 허가 · 2개 · 2030-03-17 17:46:40 UTC에 읽음"
    );
    let rows = h.read(|_, cx| list.read(cx).row_lines());
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(
        rows[1].starts_with("expired_permit · 만료 2027-01-15 08:00:00 UTC · 만료 시각 지남 · "),
        "{rows:?}"
    );

    // [Revoke] asks first: the shell's question with the row's line, [Cancel] first and on
    // Escape. Escape sends nothing; the list is back as it was.
    list.update(&mut h.cx, |l, cx| l.press_revoke(1, cx));
    h.settle();
    assert_eq!(
        overlay(&h).as_deref(),
        Some("prompt hbstudio.permits.revoke")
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
    assert_eq!(spec.title(), "무인 실행 허가를 거둠");
    assert_eq!(spec.message(), rows[1]);
    assert_eq!(
        spec.choices()
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>(),
        ["취소", "거두기"]
    );
    assert!(
        spec.detail()
            .is_some_and(|d| d.starts_with("거둔 허가는 되살릴 수 없다.")),
        "{:?}",
        spec.detail()
    );
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.permits"));
    assert_eq!(permit_requests(&program).len(), 1, "[Cancel] sends nothing");
    assert_eq!(h.read(|_, cx| list.read(cx).row_lines()), rows);

    // Confirmed: the revoke of that id goes; the answer's list replaces the rows.
    list.update(&mut h.cx, |l, cx| l.press_revoke(1, cx));
    h.settle();
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.permits"));
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            s.snapshot()
                .bench
                .pc_permits
                .listing
                .as_ref()
                .is_some_and(|l| l.permits.len() == 1)
        })
        .await;
    h.settle();
    // The lines sent are the script's request lines, the revoke of that id among them.
    let expected: Vec<&str> = SCRIPT
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .filter(|l| l.contains(hbs_station::ControlMethod::PermitManage.as_str()))
        .collect();
    assert_eq!(expected.len(), 4);
    assert_eq!(permit_requests(&program), expected[..2]);
    assert_eq!(h.read(|_, cx| list.read(cx).row_lines()), [rows[0].clone()]);

    // A revoke the engine refuses: the row stays and the reason is said.
    list.update(&mut h.cx, |l, cx| l.press_revoke(0, cx));
    h.settle();
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            s.snapshot().bench.pc_permits.failure.is_some()
        })
        .await;
    h.settle();
    let failure = h.read(|_, cx| list.read(cx).failure().map(str::to_owned));
    assert!(
        failure
            .as_deref()
            .is_some_and(|f| f.starts_with("example_permit · 거두기 · ")
                && f.ends_with("이유 · 허가 example_permit 없음")),
        "{failure:?}"
    );
    assert_eq!(h.read(|_, cx| list.read(cx).row_lines()), [rows[0].clone()]);

    // [Refresh] reads again.
    list.update(&mut h.cx, |l, cx| l.press_refresh(cx));
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            s.snapshot()
                .bench
                .pc_permits
                .listing
                .as_ref()
                .is_some_and(|l| l.permits.is_empty())
        })
        .await;
    h.settle();
    assert!(h.read(|_, cx| list.read(cx).says_none()));
    assert_eq!(permit_requests(&program), expected);
    let bench = h.read(|_, cx| station.read(cx).snapshot().bench.clone());
    assert_eq!((bench.connection, bench.pending), (None, None));
    assert!(bench.observation.is_none());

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

/// No key can revoke a permit (ADR 0065, ADR 0072): of the registered commands only two name a
/// permit, the issue (`키 없음`) and the list (`자유`, it opens a window and reads); the revoke is
/// the list's button behind a person's question and is no command, so neither the key file nor
/// the key editor has an action to give a key to. Catches the issue's or the list's policy
/// changed, and a revoke command named as one. A revoke under another name is caught by
/// `uxr_t2::revoke`, which reads where a revoke can start from.
#[test]
fn no_command_and_so_no_key_revokes_a_permit() {
    let permits: Vec<_> = hbstudio::COMMAND_KEY_POLICIES
        .iter()
        .filter(|(id, _, _)| id.contains("permit") || id.contains("revoke"))
        .map(|(id, policy, shows)| (*id, *policy, *shows))
        .collect();
    assert_eq!(
        permits,
        [
            ("hbstudio.bench.permit", hbs_keymap::KeyPolicy::NoKey, None),
            ("hbstudio.bench.permits", hbs_keymap::KeyPolicy::Free, None),
        ]
    );
}
