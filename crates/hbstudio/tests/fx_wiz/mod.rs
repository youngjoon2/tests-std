//! Package FX-WIZ (judgment 96, wave 3): the bench panel's [Discover] discovers only, the bench
//! page has the panel's discovery, identity check and connection, and a press without a DUT or
//! bench goes on after the choice with the same checks (FR-UXB-20, FR-UXA-46). Through the
//! assembly, windowless: the demo pack's project and the bench files of stage 4, the station's
//! hand-driven peer for the engine (no device, no port, no process), the test platform's keys.
//! The setup wizard's steps (FR-UXB-21) are tested in `hbs_view_bench`'s `tests/setup`.
//!
//! - `reasons`: package FX-WIZ2, the one reason of an off bench action in the palette, the
//!   panel and the bench page.

mod reasons;

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_station::{
    BenchDevice, BenchObservation, BenchPhase, DeviceIdentity, DevicePhase, DiscoveryCandidate,
    DiscoveryHint, Known, Station,
    fixtures::{BenchBarrier, BenchCall, DiscoveryResult, attach_bench},
};
use hbs_workspace::{PackPlaceInputs, StoreRoot};

use crate::{
    scenario::shell,
    support::{AppHarness, ScratchApp},
};

/// The overlay's finder id, or what else it shows.
fn overlay(h: &AppHarness) -> Option<String> {
    let shell = shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(ShellOverlay::Finder { id }) => Some(id.as_str().to_owned()),
        Some(ShellOverlay::Dialog { id }) => Some(format!("dialog {}", id.as_str())),
        Some(ShellOverlay::Prompt { id }) => Some(format!("prompt {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

fn click(h: &mut AppHarness, selector: &str) {
    let mut main = h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
    drop(main);
    h.settle();
}

const BENCH_MORE: &str = "shell-panel-menu-hbstudio.panel.bench";

fn choose_bench_action(h: &mut AppHarness, title: &str) {
    click(h, BENCH_MORE);
    click(h, &hbs_ui::text_selector(title));
}

/// Chooses the row of the finder on screen that `query` finds first.
fn choose(h: &mut AppHarness, query: &str) {
    let shell = shell(h);
    let picker =
        h.cx.read(|cx| shell.read(cx).finder().expect("no finder on screen"));
    let mut main = h.main_window();
    crate::start::type_query(&mut main, &picker, query);
    main.key("enter");
    drop(main);
    h.settle();
}

fn is_drawn(h: &mut AppHarness, selector: &str) -> bool {
    let mut main = h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    main.cx.debug_bounds(selector).is_some()
}

/// The demo pack's project (allowed by its trust record) with the DUT profiles and the bench
/// file of stage 4, opened, the bench panel shown, the station held by the fixture peer.
fn bench_project(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness, BenchBarrier) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    for (relative, bytes) in [
        (
            "hbstudio.toml",
            include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml").as_slice(),
        ),
        (
            ".hbstudio/packs/demo/pack.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml")
                .as_slice(),
        ),
        (
            ".hbstudio/packs/demo/fan.driver.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml")
                .as_slice(),
        ),
        (
            ".hbstudio/packs/demo/types/fan.type.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml")
                .as_slice(),
        ),
        (
            ".hbstudio/packs/demo/commands/fan.hbt",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt")
                .as_slice(),
        ),
        (
            "leaf.dut.toml",
            include_bytes!("../../../../fixtures/s4/bench/leaf.dut.toml").as_slice(),
        ),
        (
            "parent.dut.toml",
            include_bytes!("../../../../fixtures/s4/bench/parent.dut.toml").as_slice(),
        ),
        (
            "settings.bench.toml",
            include_bytes!("../../../../fixtures/s4/bench/settings.bench.toml").as_slice(),
        ),
    ] {
        scratch.write(&scratch.project_path(relative), bytes);
    }
    let machine = scratch.root().join("machine");
    scratch.write(
        &machine.join("trust.json"),
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    );
    std::fs::create_dir_all(scratch.product_place()).unwrap();
    let inputs = scratch.inputs().with_pack_places(
        PackPlaceInputs::new(Arc::from(scratch.product_place()))
            .with_trust_root(StoreRoot::new(machine)),
    );
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let station: gpui::Entity<Station> = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| attach_bench(s, 12, peer.clone(), cx));
    let shell = shell(&h);
    h.main_window()
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel("hbstudio.panel.bench", true, w, cx)
            })
        })
        .unwrap();
    h.settle();
    (scratch, h, peer)
}

fn observation(session: u64, identity: DeviceIdentity) -> BenchObservation {
    BenchObservation {
        session,
        revision: Some(1),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: Some("a".repeat(64)),
        devices: vec![BenchDevice {
            device: "sensor".into(),
            connection: "sensor".into(),
            state: Known::Known(DevicePhase::Disconnected),
            identity: Known::Known(identity),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![],
        }],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    }
}

/// FR-UXB-20 (1): the panel's [Discover] finds addresses and nothing else: a finder of the
/// registry's drivers and transports, then the station's discovery request, the answer drawn in
/// the panel's tree. [Bench setup] still opens the wizard. Catches [Discover] opening the setup
/// wizard again (as before FX-WIZ), a discovery sent for another driver or transport, and an
/// answer the panel does not show.
#[gpui::test]
fn the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard(cx: &mut TestAppContext) {
    let (scratch, mut h, peer) = bench_project(cx, "fx-wiz-discover");
    click(&mut h, "bench-discover-label");
    assert_eq!(overlay(&h).as_deref(), Some("hbstudio.bench.discover-pick"));
    assert!(peer.next_call().is_none());
    choose(&mut h, "serial");
    assert_eq!(overlay(&h), None);
    let Some(BenchCall::Discover(query, reply)) = peer.next_call() else {
        panic!("expected one discovery request")
    };
    assert_eq!(
        (query.driver.as_str(), query.transport.as_str()),
        ("demo.fan_ascii", "serial")
    );
    assert!(
        reply
            .send(Ok(DiscoveryResult {
                candidates: vec![DiscoveryCandidate {
                    address: "serial:usb=FFFF:0001:EXAMPLE0001".into(),
                    hint: DiscoveryHint {
                        serial: Some("EXAMPLE0001".into()),
                        ..Default::default()
                    },
                }],
                issues: vec![],
            }))
            .is_ok()
    );
    h.settle();
    h.main_window().draw();
    let rows = h.read(|a, cx| {
        a.bench_panel()
            .unwrap()
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|r| r.label.as_deref().unwrap_or("").to_owned())
            .collect::<Vec<_>>()
    });
    assert!(
        rows.iter().any(|r| r == "탐색 · demo.fan_ascii · serial")
            && rows.iter().any(|r| r == "serial:usb=FFFF:0001:EXAMPLE0001"),
        "{rows:?}"
    );
    assert!(peer.next_call().is_none());
    choose_bench_action(&mut h, "벤치 설정…");
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    assert!(peer.next_call().is_none());
    drop(h);
    scratch.finish();
}

/// FR-UXB-20 (2): with no DUT or bench chosen, [Connect] asks for the DUT, then the bench, and
/// goes on: the same preflight of the saved files, the same human confirmation, then the
/// connection; [Run preflight] whose finder is dismissed asks nothing, then or later. Catches a
/// press dropped after the choice (to be pressed again, as before FX-WIZ), a press that skips
/// the confirmation, and a dismissed press that fires on a later choice.
#[gpui::test]
fn a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h, peer) = bench_project(cx, "fx-wiz-resume");
    click(&mut h, "bench-connect-label");
    assert_eq!(overlay(&h).as_deref(), Some(hbstudio::COMMAND_PICK_DUT));
    choose(&mut h, "leaf.dut.toml");
    assert_eq!(overlay(&h).as_deref(), Some("hbstudio.pick-bench"));
    assert!(peer.next_call().is_none());
    choose(&mut h, "settings.bench.toml");
    let Some(BenchCall::Inspect(pins, answer)) = peer.next_call() else {
        panic!("the press did not go on with the preflight")
    };
    assert!(pins.bench.path.ends_with("settings.bench.toml"));
    assert!(pins.profile_chain[0].path.ends_with("leaf.dut.toml"));
    assert!(pins.profile_chain[1].path.ends_with("parent.dut.toml"));
    assert!(
        answer
            .send(Ok(observation(0, DeviceIdentity::Undeclared)))
            .is_ok()
    );
    h.settle();
    // The connection waits for the person's confirmation, its first choice Cancel.
    assert_eq!(
        overlay(&h).as_deref(),
        Some("prompt hbstudio.bench.connect")
    );
    assert!(peer.next_call().is_none());
    h.main_window().key("right");
    h.main_window().key("enter");
    h.settle();
    let Some(BenchCall::Connect(open, _reply)) = peer.next_call() else {
        panic!("the confirmed connection did not go")
    };
    assert_eq!(open, pins);
    assert!(peer.next_call().is_none());
    drop(h);
    scratch.finish();

    // A dismissed finder ends the press: nothing now, nothing on a later choice.
    let (scratch, mut h, peer) = bench_project(cx, "fx-wiz-dismiss");
    choose_bench_action(&mut h, "사전 점검 시작");
    assert_eq!(overlay(&h).as_deref(), Some(hbstudio::COMMAND_PICK_DUT));
    h.main_window().key("escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    click(&mut h, "status-pick-dut-label");
    choose(&mut h, "leaf.dut.toml");
    click(&mut h, "status-pick-bench-label");
    choose(&mut h, "settings.bench.toml");
    let chosen = h.read(|a, cx| a.models().context().read(cx).snapshot());
    assert!(chosen.dut.is_some() && chosen.bench.is_some());
    assert!(peer.next_call().is_none());
    drop(h);
    scratch.finish();
}

/// FR-UXA-46, FR-UXB-20: the bench page (the bench file's field view) has [Discover],
/// [Identity check] and [Connect], each the panel's request by the panel's way: the same
/// discovery finder, the page's file chosen as the bench then the DUT asked for and the same
/// preflight, the same confirmation before connecting; the page shows the identity with its
/// stage; once connected its buttons are off for the panel's reason. Catches a page without the
/// actions, a page action that asks for another request or file than the panel's, a connection
/// without the confirmation, and a page reason that differs from the panel's.
#[gpui::test]
fn the_bench_page_asks_for_the_panels_requests_by_the_panels_way(cx: &mut TestAppContext) {
    let (scratch, mut h, peer) = bench_project(cx, "fx-wiz-page");
    // The page the tab makes, to read its rows.
    let page = std::rc::Rc::new(std::cell::RefCell::new(None));
    let keep = page.clone();
    let _made = h.cx.update(|cx| {
        cx.observe_new(move |_: &mut hbs_view_bench::BenchEditor, _, cx| {
            *keep.borrow_mut() = Some(cx.entity());
        })
    });
    crate::start::open(&mut h, &scratch.project_path("settings.bench.toml"));
    h.settle();
    let page: gpui::Entity<hbs_view_bench::BenchEditor> =
        page.borrow().clone().expect("the bench page was not made");
    // [Discover]: the panel's finder.
    click(&mut h, "bench-page-discover-label");
    assert_eq!(overlay(&h).as_deref(), Some("hbstudio.bench.discover-pick"));
    choose(&mut h, "tcp");
    let Some(BenchCall::Discover(query, reply)) = peer.next_call() else {
        panic!("expected the page's discovery")
    };
    assert_eq!(
        (query.driver.as_str(), query.transport.as_str()),
        ("demo.fan_ascii", "tcp")
    );
    assert!(
        reply
            .send(Ok(DiscoveryResult {
                candidates: vec![],
                issues: vec![],
            }))
            .is_ok()
    );
    h.settle();
    // [Identity check]: the page's file is the bench; the DUT is asked for; the preflight goes.
    click(&mut h, "bench-page-identify-label");
    let chosen = h.read(|a, cx| a.models().context().read(cx).snapshot());
    assert_eq!(
        chosen.bench.as_deref(),
        Some(scratch.project_path("settings.bench.toml").as_path())
    );
    assert_eq!(overlay(&h).as_deref(), Some(hbstudio::COMMAND_PICK_DUT));
    choose(&mut h, "leaf.dut.toml");
    let Some(BenchCall::Inspect(pins, answer)) = peer.next_call() else {
        panic!("expected the page's preflight")
    };
    assert!(pins.bench.path.ends_with("settings.bench.toml"));
    assert!(pins.profile_chain[0].path.ends_with("leaf.dut.toml"));
    assert!(
        answer
            .send(Ok(observation(0, DeviceIdentity::Undeclared)))
            .is_ok()
    );
    h.settle();
    // A preflight asks no confirmation; its identity is the declaration's, at its stage.
    assert_eq!(overlay(&h), None);
    h.main_window().draw();
    let rows = h.cx.read(|cx| {
        page.read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|r| {
                (
                    r.label.as_deref().unwrap_or("").to_owned(),
                    r.detail.as_deref().unwrap_or("").to_owned(),
                )
            })
            .collect::<Vec<_>>()
    });
    assert!(
        rows.contains(&(
            "sensor · 신원".to_owned(),
            "연결 안 됨 · 선언 없음 · 사전 점검".to_owned()
        )),
        "{rows:?}"
    );
    // [Connect]: the same preflight, the same confirmation, then the connection.
    click(&mut h, "bench-page-connect-label");
    let Some(BenchCall::Inspect(again, answer)) = peer.next_call() else {
        panic!("expected the preflight before connecting")
    };
    assert_eq!(again, pins);
    assert!(
        answer
            .send(Ok(observation(0, DeviceIdentity::Undeclared)))
            .is_ok()
    );
    h.settle();
    assert_eq!(
        overlay(&h).as_deref(),
        Some("prompt hbstudio.bench.connect")
    );
    h.main_window().key("right");
    h.main_window().key("enter");
    h.settle();
    let Some(BenchCall::Connect(open, reply)) = peer.next_call() else {
        panic!("the confirmed connection did not go")
    };
    assert_eq!(open, pins);
    assert!(
        reply
            .send(Ok(observation(41, DeviceIdentity::Matched)))
            .is_ok()
    );
    h.settle();
    // Connected: the page's three and the panel's are off for one reason; a press asks nothing.
    for id in [
        "bench-page-discover",
        "bench-page-identify",
        "bench-page-connect",
        "bench-discover",
        "bench-connect",
    ] {
        let selector = format!("{id}-unavailable:쓸 수 없음(벤치가 연결되어 있음)");
        assert!(is_drawn(&mut h, &selector), "{selector}");
    }
    click(&mut h, BENCH_MORE);
    let disabled = "menu-note:사전 점검 시작:쓸 수 없음(벤치가 연결되어 있음)";
    assert!(is_drawn(&mut h, disabled));
    click(&mut h, disabled);
    assert!(peer.next_call().is_none());
    h.main_window().key("escape");
    click(&mut h, "bench-page-connect-label");
    assert!(peer.next_call().is_none());
    drop(h);
    scratch.finish();
}
