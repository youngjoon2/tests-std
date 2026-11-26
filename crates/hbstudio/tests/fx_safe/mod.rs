//! Package FX-SAFE (FR judgment 96, FR-GAP-12; `hbstudio.md` "연결 없이 안전 상태로"): the
//! channels an earlier session left in this PC's energization ledger are named at start and
//! when a project opens, with their bench file and [안전 상태로]; that action, the status bar's
//! [안전 상태로] without a connection and a `통전 가능성 남음` row of the bench panel ask the
//! engine to make them safe on `hbs safe --bench`'s path (`bench.recover`).
//!
//! The engine is the supervised replay peer `hbs-peer.exe` with the hand transcripts of
//! `fixtures/s9/safe/`; the ledger is the scratch app's machine store (never the product's).
//! Nothing here opens a device: the real engine's path is `hbs_cli`'s `bench_run::interactive::
//! recovery` tests.
//!
//! - `status_bar`: the status bar's [안전 상태로] without a connection (package FX-SAFE2).
//! - `settings`: the settings window's [안전 상태로] under the status bar's condition, and the
//!   button of both windows while the ledger could not be read (package FX-SAFE3).

mod settings;
mod status_bar;

use crate::support::{AppHarness, ScratchApp};
use gpui::{Subscription, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_station::{RecoveryAnswer, SessionEnd, SessionState, StationEvent, StationSnapshot};
use std::{
    cell::RefCell,
    collections::VecDeque,
    fs,
    future::poll_fn,
    path::{Path, PathBuf},
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};

const LEDGER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize.json");
const AFTER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize-after.json");
const ANSWERED: &str = include_str!("../../../../fixtures/s9/safe/recover.transcript");
const LOST: &str = include_str!("../../../../fixtures/s9/safe/recover-lost.script");
const BEHIND: &str = include_str!("../../../../fixtures/s9/safe/recover-after-discover.transcript");
const PROMPT: &str = "hbstudio.bench.left-energized";
const CHANNEL_1: &str = "벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main";
const CHANNEL_2: &str = "벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux";

fn supervisor(name: &str) -> bool {
    hbs_testkit::supervise(
        name,
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
}

/// The station's events, awaited as they come (no sleep: the peer's answers drive them).
struct States {
    ready: Rc<RefCell<(VecDeque<StationEvent>, Option<Waker>)>>,
    _subscription: Subscription,
}
impl States {
    fn watch(h: &mut AppHarness) -> States {
        let station = h.read(|a, _| a.models().station().unwrap().clone());
        let ready: Rc<RefCell<(VecDeque<StationEvent>, Option<Waker>)>> = Rc::default();
        let sink = ready.clone();
        let subscription = h.cx.update(|cx| {
            cx.subscribe(&station, move |_, event: &StationEvent, _| {
                let mut ready = sink.borrow_mut();
                ready.0.push_back(event.clone());
                if let Some(waker) = ready.1.take() {
                    waker.wake();
                }
            })
        });
        States {
            ready,
            _subscription: subscription,
        }
    }
    async fn next(&self) -> StationEvent {
        poll_fn(|cx| {
            let mut ready = self.ready.borrow_mut();
            match ready.0.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    ready.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
    /// The station's snapshot once `holds` is true of it: the current one is looked at first,
    /// then again after each event (an event can carry two changes at once).
    async fn until(
        &self,
        h: &AppHarness,
        holds: impl Fn(&StationSnapshot) -> bool,
    ) -> std::sync::Arc<StationSnapshot> {
        loop {
            let now = h.read(|a, cx| a.models().station().unwrap().read(cx).snapshot());
            if holds(&now) {
                return now;
            }
            let _ = self.next().await;
        }
    }
    /// The answer of the recovery the app sent.
    async fn answer(&self, h: &AppHarness) -> RecoveryAnswer {
        let now = self
            .until(h, |s| {
                s.bench
                    .recovery
                    .as_ref()
                    .is_some_and(|r| r.answer != RecoveryAnswer::Pending)
            })
            .await;
        now.bench.recovery.as_ref().unwrap().answer.clone()
    }
    async fn exit(&self, h: &AppHarness) -> SessionEnd {
        let now = self
            .until(h, |s| matches!(s.session, SessionState::Ended(_)))
            .await;
        match &now.session {
            SessionState::Ended(end) => end.clone(),
            other => panic!("{other:?}"),
        }
    }
}

/// A scratch app whose engine is the replay peer with `script` and whose ledger holds the two
/// hand channels of bench `desk3`; the example project (`benches/desk3.bench.toml`) is beside.
fn scratch(name: &str, script: &str) -> (ScratchApp, hbstudio::AppInputs, PathBuf) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let program = inputs.engine().unwrap().path().to_owned();
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    fs::write(hbs_testkit::peer::script_path(&program), script).unwrap();
    scratch.write(&scratch.root().join("station/energize.json"), LEDGER);
    (scratch, inputs, program)
}

fn overlay(h: &AppHarness) -> Option<String> {
    h.read(|a, cx| match a.shell().unwrap().read(cx).overlay() {
        Some(ShellOverlay::Prompt { id }) => Some(id.as_str().to_owned()),
        Some(_) => Some("other".into()),
        None => None,
    })
}

/// The detail of the prompt on screen, in the window's language.
fn prompt_detail(h: &AppHarness) -> String {
    h.read(|a, cx| {
        a.shell()
            .unwrap()
            .read(cx)
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .detail()
            .unwrap()
            .to_owned()
    })
}

fn notices(h: &AppHarness) -> Vec<String> {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(n, _)| n.text.to_string())
            .collect()
    })
}

/// The channels of the station's last ledger read, as `<bench> <channel>`.
fn ledger(h: &AppHarness) -> Vec<String> {
    h.read(|a, cx| {
        a.models()
            .station()
            .unwrap()
            .read(cx)
            .snapshot()
            .bench
            .ledger_channels()
            .iter()
            .map(|c| format!("{} {}", c.bench, c.channel))
            .collect()
    })
}

/// The bench panel the harness opened.
fn panel(h: &AppHarness) -> gpui::Entity<hbs_view_bench::BenchPanel> {
    h.read(|a, _| a.bench_panel().unwrap())
}

/// The requests the peer received, masked, without the heartbeats: those of `script`.
fn check_journal(program: &Path, script: &str) {
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(program)).unwrap();
    let heartbeat = hbs_station::ControlMethod::Heartbeat.as_str();
    let observed: Vec<_> = journal
        .lines()
        .skip(1)
        .filter(|line| !line.contains(heartbeat))
        .map(|line| hbs_station::fixtures::mask_transcript_line(line).unwrap())
        .collect();
    let expected: Vec<_> = script
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect();
    assert_eq!(observed, expected);
}

fn open_project(h: &mut AppHarness, scratch: &ScratchApp) {
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
}

/// Catches a start that names no channel or no bench file, a project opened without the
/// ledger read again for it, a prompt whose [안전 상태로] does not reach the engine (or needs a
/// connection), a result said in other words than the engine's, and a ledger counted down
/// from the answer (fix F3): the stand-in engine clears channel 1 from the file as the real one
/// does when it confirms it, and meanwhile another session left a channel of bench `lab2`; only
/// the read after the answer finds both, while the answer counted off the first read leaves
/// channel 2 alone.
#[gpui::test]
async fn the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "fx_safe::the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection",
    ) {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-prompt", ANSWERED);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    assert_eq!(
        prompt_detail(&h),
        format!(
            "통전 가능성 남음 · {CHANNEL_1} · 벤치 파일 · 쓸 수 없음(열린 프로젝트 없음)\n\
             통전 가능성 남음 · {CHANNEL_2} · 벤치 파일 · 쓸 수 없음(열린 프로젝트 없음)"
        )
    );
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    // R1: the start notice says the way without a connection.
    let start = format!(
        "통전 가능성 남음 · {CHANNEL_1}; {CHANNEL_2} · [안전 상태로]로 벤치를 연결하지 않고 저장된 안전 계획을 보내거나 장비를 직접 확인하세요"
    );
    assert!(notices(&h).contains(&start), "{:?}", notices(&h));
    crate::scenario::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    open_project(&mut h, &scratch);
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    let bench = scratch.project_path("benches/desk3.bench.toml");
    assert_eq!(
        prompt_detail(&h),
        format!(
            "통전 가능성 남음 · {CHANNEL_1} · 벤치 파일 {0}\n\
             통전 가능성 남음 · {CHANNEL_2} · 벤치 파일 {0}",
            bench.display()
        )
    );
    let states = States::watch(&mut h);
    scratch.write(&scratch.root().join("station/energize.json"), AFTER);
    crate::scenario::press(&mut h, "right");
    crate::scenario::press(&mut h, "enter");
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Answered(_)), "{answer:?}");
    h.settle();
    assert_eq!(
        notices(&h).last().map(String::as_str),
        Some(
            format!(
                "연결 없이 안전 상태로 · 벤치 파일 {} · 안전 미확인; 확인됨 · {CHANNEL_1} · 엔진이 기록부 항목을 지움; 실패 · {CHANNEL_2}",
                bench.display()
            )
            .as_str()
        )
    );
    assert_eq!(ledger(&h), ["desk3 2", "lab2 1"]);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let snap = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(
        (snap.bench.connection, &snap.bench.observation),
        (None, &None)
    );
    assert_eq!(
        snap.bench.recovery.as_ref().map(|r| r.bench.to_string()),
        Some(bench.display().to_string())
    );
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, ANSWERED);
    drop(h);
    scratch.finish();
}

/// Catches a lost answer said as a result or sent again: after Ctrl+Shift+F12 without a
/// connection, each channel asked for is `알 수 없음` with the loss, and the ledger read again
/// still holds both. Also catches a status bar [안전 상태로] that cannot reach the ledger's
/// channels without a connection.
#[gpui::test]
async fn a_lost_answer_leaves_each_channel_unknown_and_in_the_ledger(cx: &mut TestAppContext) {
    if supervisor("fx_safe::a_lost_answer_leaves_each_channel_unknown_and_in_the_ledger") {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-lost", LOST);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    let states = States::watch(&mut h);
    crate::scenario::press(&mut h, "ctrl-shift-f12");
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Lost(_)), "{answer:?}");
    h.settle();
    let said = notices(&h).last().cloned().unwrap();
    let bench = scratch.project_path("benches/desk3.bench.toml");
    assert!(
        said.starts_with(&format!(
            "연결 없이 안전 상태로 · 벤치 파일 {} · 알 수 없음 · 응답을 잃음: ",
            bench.display()
        )),
        "{said}"
    );
    for channel in [CHANNEL_1, CHANNEL_2] {
        assert!(
            said.contains(&format!("; 알 수 없음 · {channel} · 응답을 잃음: ")),
            "{said}"
        );
    }
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 1 });
    check_journal(&program, LOST);
    drop(h);
    scratch.finish();
}

/// Catches a `통전 가능성 남음` row whose action does not reach the engine, or asks for another
/// bench or other channels than the ledger's of that bench.
#[gpui::test]
async fn a_ledger_row_of_the_bench_panel_makes_its_bench_safe(cx: &mut TestAppContext) {
    if supervisor("fx_safe::a_ledger_row_of_the_bench_panel_makes_its_bench_safe") {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-row", ANSWERED);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "escape");
    h.settle();
    let states = States::watch(&mut h);
    let panel = panel(&h);
    panel.update(&mut h.cx, |_, cx| {
        cx.emit(hbs_view_bench::LedgerSafe {
            bench: "desk3".into(),
        })
    });
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Answered(_)), "{answer:?}");
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let recovery = station.read_with(&h.cx, |s, _| s.snapshot().bench.recovery.clone().unwrap());
    assert_eq!(
        recovery
            .asked
            .iter()
            .map(|c| (c.bench.as_str(), c.channel.as_str(), c.role.as_str()))
            .collect::<Vec<_>>(),
        [("desk3", "1", "main"), ("desk3", "2", "aux")]
    );
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, ANSWERED);
    drop(h);
    scratch.finish();
}

/// FX-SAFE fix F2 (a, c). Catches "안전 상태로" without a connection that goes by another read
/// of the ledger than the bench panel's rows: the app starts with an empty ledger, an earlier
/// engine leaves bench `desk3`'s channels in it meanwhile, and only the panel's [통전 기록부 다시
/// 읽기] finds them. Before that read a row's press says the present reason; after it a press
/// for a bench the read does not hold is said, not dropped, and the status bar's [안전 상태로]
/// asks the engine for the channels of the panel's read.
#[gpui::test]
async fn the_bench_panels_ledger_read_is_what_make_safe_goes_by(cx: &mut TestAppContext) {
    if supervisor("fx_safe::the_bench_panels_ledger_read_is_what_make_safe_goes_by") {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-reread", ANSWERED);
    let file = scratch.root().join("station/energize.json");
    fs::remove_file(&file).unwrap();
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    open_project(&mut h, &scratch);
    assert_eq!(overlay(&h), None);
    assert!(ledger(&h).is_empty());
    let press = |h: &mut AppHarness, bench: &str| {
        let bench = bench.to_owned();
        panel(h).update(&mut h.cx, |_, cx| {
            cx.emit(hbs_view_bench::LedgerSafe {
                bench: bench.into(),
            })
        });
        h.settle();
        notices(h).last().cloned().unwrap()
    };
    assert_eq!(
        press(&mut h, "desk3"),
        "연결 없이 안전 상태로 · 쓸 수 없음(마지막 조회의 통전 기록부에 벤치 desk3의 채널 없음)"
    );
    scratch.write(&file, LEDGER);
    panel(&h).update(&mut h.cx, |p, cx| p.read_ledger(cx));
    h.settle();
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    assert_eq!(
        press(&mut h, "ghost"),
        "연결 없이 안전 상태로 · 쓸 수 없음(마지막 조회의 통전 기록부에 벤치 ghost의 채널 없음)"
    );
    let states = States::watch(&mut h);
    crate::scenario::press(&mut h, "ctrl-shift-f12");
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Answered(_)), "{answer:?}");
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let recovery = station.read_with(&h.cx, |s, _| s.snapshot().bench.recovery.clone().unwrap());
    assert_eq!(
        recovery
            .asked
            .iter()
            .map(|c| (c.bench.as_str(), c.channel.as_str()))
            .collect::<Vec<_>>(),
        [("desk3", "1"), ("desk3", "2")]
    );
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, ANSWERED);
    drop(h);
    scratch.finish();
}

/// FX-SAFE fix F4. Catches a press of [안전 상태로] behind another bench request (a discovery)
/// that shows nothing until that answer, or that is sent beside it or dropped: the press says
/// at once, in the fixed words, that it waits, and it goes after the discovery's answer.
#[gpui::test]
async fn a_press_behind_another_bench_request_says_it_waits_and_goes_after_it(
    cx: &mut TestAppContext,
) {
    if supervisor("fx_safe::a_press_behind_another_bench_request_says_it_waits_and_goes_after_it") {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-behind", BEHIND);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "escape");
    h.settle();
    let states = States::watch(&mut h);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station
        .update(&mut h.cx, |s, cx| s.start_session(cx))
        .unwrap();
    states.until(&h, |s| s.session == SessionState::Ready).await;
    let bench_panel = panel(&h);
    h.update(|_, cx| {
        station
            .update(cx, |s, cx| {
                s.request_bench(
                    hbs_station::BenchRequest::Discover(hbs_station::DiscoveryQuery {
                        driver: "rigol.dp800".into(),
                        transport: "tcp".into(),
                    }),
                    cx,
                )
            })
            .unwrap();
        bench_panel.update(cx, |_, cx| {
            cx.emit(hbs_view_bench::LedgerSafe {
                bench: "desk3".into(),
            })
        });
    });
    let bench = scratch.project_path("benches/desk3.bench.toml");
    assert_eq!(
        notices(&h).last().map(String::as_str),
        Some(
            format!(
                "연결 없이 안전 상태로 · 벤치 파일 {} · 요청됨 · 엔진 응답 대기 · 앞선 벤치 요청의 답 뒤에 보냄",
                bench.display()
            )
            .as_str()
        )
    );
    let snap = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(
        (snap.bench.pending, &snap.bench.recovery),
        (Some(hbs_station::BenchOperation::Discover), &None)
    );
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Answered(_)), "{answer:?}");
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, BEHIND);
    drop(h);
    scratch.finish();
}

/// Catches a bench whose file is not in the project sent anyway (to another file, or the first
/// of several) or dropped silently: the press says which bench and why, and no engine starts.
#[gpui::test]
fn a_bench_without_its_file_in_the_project_is_said_and_not_sent(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-safe-no-file");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let ledger = std::str::from_utf8(LEDGER)
        .unwrap()
        .replace("\"desk3\"", "\"ghost\"");
    let store = scratch.root().join("station");
    scratch.write(&store.join("energize.json"), ledger.as_bytes());
    scratch.write_project();
    let places = hbs_workspace::PackPlaceInputs::new(std::sync::Arc::from(scratch.product_place()))
        .with_trust_root(hbs_workspace::StoreRoot::new(store));
    let mut h = AppHarness::start(cx, scratch.inputs().with_pack_places(places)).unwrap();
    h.settle();
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    assert!(
        prompt_detail(&h).contains("벤치 파일 · 쓸 수 없음(프로젝트에 ghost.bench.toml 없음)"),
        "{}",
        prompt_detail(&h)
    );
    crate::scenario::press(&mut h, "right");
    crate::scenario::press(&mut h, "enter");
    h.settle();
    assert_eq!(
        notices(&h).last().map(String::as_str),
        Some(
            "안전 상태로 · 벤치 ghost · 벤치 파일 · 쓸 수 없음(프로젝트에 ghost.bench.toml 없음) · 요청을 보내지 않음: 장비를 직접 확인하세요"
        )
    );
    let session = h.read(|a, cx| {
        a.models()
            .station()
            .unwrap()
            .read(cx)
            .snapshot()
            .session
            .clone()
    });
    assert_eq!(session, SessionState::Idle);
    scratch.finish();
}

/// Catches a recovery whose engine session does not start, retried with a session after
/// session or dropped silently: the press says at once that it waits for the session (fix F4),
/// one start, its end said with what to do, nothing waits after.
#[gpui::test]
fn an_engine_that_does_not_start_is_said_once_and_nothing_waits(cx: &mut TestAppContext) {
    if supervisor("fx_safe::an_engine_that_does_not_start_is_said_once_and_nothing_waits") {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe-no-engine", ANSWERED);
    fs::remove_file(&program).unwrap();
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "right");
    crate::scenario::press(&mut h, "enter");
    h.settle();
    let snap = h.read(|a, cx| a.models().station().unwrap().read(cx).snapshot());
    assert!(
        matches!(
            snap.session,
            SessionState::Ended(SessionEnd::Unavailable(_))
        ),
        "{:?}",
        snap.session
    );
    assert_eq!(snap.generation, 1);
    assert_eq!(snap.bench.recovery, None);
    let waits = format!(
        "연결 없이 안전 상태로 · 벤치 파일 {} · 요청됨 · 엔진 응답 대기 · 엔진 세션이 준비되면 보냄",
        scratch.project_path("benches/desk3.bench.toml").display()
    );
    let all = notices(&h);
    assert_eq!(all.iter().filter(|n| **n == waits).count(), 1, "{all:?}");
    let said = notices(&h).last().cloned().unwrap();
    assert!(
        said.starts_with("연결 없이 안전 상태로 · 쓸 수 없음(엔진 세션이 끝남: ")
            && said.ends_with(") · 요청을 보내지 않음: 장비를 직접 확인하세요"),
        "{said}"
    );
    assert!(!hbs_testkit::peer::journal_path(&program).exists());
    drop(h);
    scratch.finish();
}
