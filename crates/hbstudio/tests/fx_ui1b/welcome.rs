//! The welcome page's actions (FR-UXA-18): while a bench is connected or a run goes on, the
//! example and the bench setup are drawn disabled with their reason, and a press still says why.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_station::{
    BenchObservation, BenchPhase, Known,
    fixtures::{BenchBarrier, attach_bench, publish},
};

use crate::scenario::{notices, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// Holds an open bench connection `7`, disarmed.
fn connect(h: &mut AppHarness) -> BenchBarrier {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(1),
            idle_time: None,
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        }));
        publish(s, snapshot, cx);
    });
    h.settle();
    peer
}

/// FR-UXA-18 (the welcome page): catches the two welcome actions drawn enabled while they
/// cannot be used. With a bench connected, `시뮬레이션 벤치에서 예제 열기` and `내 벤치 설정` are
/// drawn disabled with `쓸 수 없음(벤치 연결 또는 실행 중)` and `폴더 열기` is not; a press on the
/// example still gives the notice. Before FX-UI1b both were plain buttons.
#[gpui::test]
fn the_welcome_actions_say_when_they_cannot_be_used(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-welcome-busy");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let reason = |i: usize| -> &'static str {
        [
            "welcome-action-0-unavailable:쓸 수 없음(벤치 연결 또는 실행 중)",
            "welcome-action-1-unavailable:쓸 수 없음(벤치 연결 또는 실행 중)",
            "welcome-action-2-unavailable:쓸 수 없음(벤치 연결 또는 실행 중)",
        ][i]
    };
    let mut main = h.main_window();
    main.draw();
    assert!(main.cx.debug_bounds(reason(0)).is_none());
    let _peer = connect(&mut h);
    let mut main = h.main_window();
    main.draw();
    assert!(main.cx.debug_bounds(reason(0)).is_some());
    assert!(main.cx.debug_bounds(reason(1)).is_some());
    assert!(main.cx.debug_bounds(reason(2)).is_none());
    let welcome = h.read(|a, _| a.welcome_view().unwrap());
    welcome.update(&mut h.cx, |_, cx| {
        cx.emit(hbs_view_welcome::WelcomeAction::OpenExample)
    });
    h.settle();
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(last, "쓸 수 없음(벤치 연결 또는 실행 중)");
}
