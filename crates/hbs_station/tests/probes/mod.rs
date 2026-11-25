use super::support::*;
use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{ClientEvent, PeerInfo, launch};
use hbs_station::{EnginePlace, EngineUnavailable, SessionState, Station};
use std::{fs, path::Path, sync::Arc};

#[gpui::test]
fn a_configured_absolute_place_does_not_claim_an_open_engine(cx: &mut TestAppContext) {
    let place = EnginePlace::new(Arc::<Path>::from(built("absent-example.exe")))
        .unwrap_or_else(|| panic!("absolute"));
    assert!(EnginePlace::new(Arc::<Path>::from(Path::new("hbs.exe"))).is_none());
    for expected in [None, Some(place)] {
        let station = cx.new(|cx| Station::new(expected.clone(), cx));
        let snapshot = cx.update(|cx| station.read(cx).snapshot());
        assert!(cx.update(|cx| Arc::ptr_eq(&snapshot, &station.read(cx).snapshot())));
        assert_eq!(snapshot.session, SessionState::Idle);
        assert_eq!(snapshot.engine, expected.ok_or(EngineUnavailable::NoPlace));
    }
}

/// V-1. A process wakes a gpui background future, and the foreground observes its result.
/// The clock sample covers the external wait with no UI timer scheduled.
#[gpui::test]
async fn real_replay_wakes_gpui_while_the_test_executor_clock_advances(cx: &mut TestAppContext) {
    if supervised("probes::real_replay_wakes_gpui_while_the_test_executor_clock_advances") {
        return;
    }
    let scratch = hbs_testkit::scratch_dir("session-probe");
    let executable = replay(&scratch, SCRIPTS[0].1);
    let executor = cx.executor();
    executor.allow_parking();
    let before = executor.now();
    let (reported, ended, exit) = cx
        .background_spawn(async move {
            let (mut control, mut events) = launch(&executable)
                .await
                .unwrap_or_else(|error| panic!("launch replay: {error:?}"));
            let initialized = control
                .handshake(PeerInfo {
                    name: "hbstudio".into(),
                    version: "test".into(),
                })
                .await
                .unwrap_or_else(|error| panic!("handshake: {error:?}"));
            let exit = control.process_exit();
            control
                .shutdown()
                .await
                .unwrap_or_else(|error| panic!("shutdown: {error:?}"));
            control.close();
            let end = events
                .next_event()
                .await
                .unwrap_or_else(|error| panic!("end notification: {error:?}"));
            (
                initialized.engine.name,
                end,
                exit.await
                    .unwrap_or_else(|error| panic!("observed OS exit: {error:?}")),
            )
        })
        .await;
    assert!(
        executor.now() > before,
        "the measured test clock advanced while parked for the real process"
    );
    assert_eq!(reported, "hbs");
    assert!(matches!(ended, Some(ClientEvent::Ended(_))));
    assert_eq!(exit, Some(0));
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("remove scratch replay: {error:?}"));
}

/// V-2. The test binary location is the anchor for the sibling executables. The scratch
/// installation is self-contained and uses the project's product pack in its actual position.
#[test]
fn test_binaries_and_pack_can_form_the_scratch_install() {
    let scratch = hbs_testkit::scratch_dir("session-install");
    let build = built("hbs.exe");
    for name in ["hbs.exe", "hbs-sim.exe", "hbs-peer.exe"] {
        let from = built(name);
        assert_eq!(from.parent(), build.parent());
        fs::copy(from, scratch.join(name))
            .unwrap_or_else(|error| panic!("declared test binary: {error:?}"));
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("workspace"));
    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap_or_else(|error| panic!("scratch pack directory: {error:?}"));
        for entry in
            fs::read_dir(from).unwrap_or_else(|error| panic!("read declared pack: {error:?}"))
        {
            let entry = entry.unwrap_or_else(|error| panic!("pack entry: {error:?}"));
            let dst = to.join(entry.file_name());
            if entry
                .file_type()
                .unwrap_or_else(|error| panic!("pack file type: {error:?}"))
                .is_dir()
            {
                copy_tree(&entry.path(), &dst);
            } else {
                fs::copy(entry.path(), dst).unwrap_or_else(|error| panic!("pack file: {error:?}"));
            }
        }
    }
    copy_tree(&repo.join("packs"), &scratch.join("packs"));
    assert!(scratch.join("packs/std/pack.toml").is_file());
    assert_eq!(SCRIPTS.len(), 8);
    assert!(
        SCRIPTS
            .iter()
            .all(|(_, s)| s.starts_with("hbs-transcript 1 control"))
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("remove scratch install: {error:?}"));
}

#[cfg(feature = "fixtures")]
#[gpui::test]
async fn hand_station_change_has_no_process_and_reaches_a_subscriber(cx: &mut TestAppContext) {
    use futures::StreamExt;
    use hbs_station::{StationEvent, StationSnapshot, fixtures};
    let station = cx.new(|cx| Station::new(None, cx));
    let mut events = cx.events(&station);
    let hand = StationSnapshot {
        engine: Err(EngineUnavailable::Missing {
            path: Path::new("C:/example/absent.exe").into(),
        }),
        session: SessionState::Idle,
        generation: 9,
        bench: Default::default(),
        run_monitor: None,
        monitor_shown: Default::default(),
    };
    station.update(cx, |s, cx| fixtures::publish(s, hand.clone(), cx));
    let Some(StationEvent::Changed(published)) = events.next().await else {
        panic!("no station change")
    };
    assert!(Arc::ptr_eq(
        &published,
        &station.read_with(cx, |s, _| s.snapshot())
    ));
    assert_eq!(published.as_ref(), &hand);
}
