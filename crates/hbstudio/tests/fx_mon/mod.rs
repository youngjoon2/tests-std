//! Package FX-MON (judgment 96, wave 3): the monitor's pickers and effect classes (FR-UXB-18),
//! through the assembly, windowless: the scenario project with the std pack's registry, a bench
//! connection held by the station's fixture peer (no device, no port), the keyboard of the test
//! platform. No sleep, no OS input.

use std::sync::Arc;

use gpui::{Focusable, TestAppContext};
use hbs_station::{
    BenchEvidence, BenchObservation, BenchPhase, EvidenceKind, EvidenceSource, EvidenceSubject,
    EvidenceValue, Known,
    fixtures::{BenchBarrier, BenchCall, attach_bench, publish},
};
use hbs_view_monitor::MonitorPick;

use crate::{
    scenario::{shell, start_scenario},
    support::{ScratchApp, WindowDriver},
};

fn evidence(kind: EvidenceKind, role: &str, requested: Option<&str>) -> BenchEvidence {
    BenchEvidence {
        kind: Known::Known(kind),
        source: Known::Known(EvidenceSource::Profile),
        subject: EvidenceSubject {
            role: Some(role.into()),
            ..Default::default()
        },
        unavailable: None,
        requested: requested.map(|t| EvidenceValue::Text(t.into())),
        observed: None,
        origin: None,
        clock: None,
        detail: None,
    }
}

fn click(main: &mut WindowDriver, selector: String) {
    main.draw();
    let selector: &'static str = Box::leak(selector.into_boxed_str());
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
}

/// The painted rows of a picker's open list: each row's name and detail, in list order.
fn painted_rows(
    main: &mut WindowDriver,
    combo: &gpui::Entity<hbs_ui::combobox::ComboBox>,
) -> Vec<(String, Option<String>)> {
    let frame = main.update(|_, cx| combo.read(cx).frame());
    let mut rows: Vec<_> = frame
        .rows
        .iter()
        .map(|r| {
            (
                r.index,
                r.candidate.label.to_string(),
                r.candidate.detail.as_ref().map(ToString::to_string),
            )
        })
        .collect();
    rows.sort_by_key(|r| r.0);
    rows.dedup_by_key(|r| r.0);
    rows.into_iter()
        .map(|(_, name, detail)| (name, detail))
        .collect()
}

/// FR-UXB-18 through the assembly: in the monitor of a connected bench, the role is chosen from
/// the roles the connection observed and the verb from those the registry's type declares, by
/// typing and the keyboard; the verb's effect class from the registry is seen in its list, in
/// the role's line and before [Manual request] as a warning (`energize`), and the request goes
/// to the station as before. Catches the fields as plain text again, the registry's class not
/// reaching the monitor, and a send path changed by the pickers.
#[gpui::test]
fn the_monitor_picks_role_and_verb_and_shows_the_effect_class_before_sending(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-mon-pickers");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let shell = shell(&h);
    let mut main = h.main_window();
    main.update(|window, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel("hbstudio.panel.monitor", false, window, cx)
        })
    })
    .unwrap();
    main.draw();
    drop(main);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observing = Some(7);
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(2),
            idle_time: None,
            closed: false,
            state: Known::Known(BenchPhase::Armed),
            fingerprint: Some("a".repeat(64)),
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![
                evidence(EvidenceKind::RoleType, "psu", Some("supply")),
                evidence(EvidenceKind::SafePosition, "psu", None),
            ],
            detail: None,
        }));
        publish(s, snapshot, cx);
    });
    h.settle();
    let panel = h.read(|a, _| a.monitor_panel().unwrap());
    let role =
        h.cx.read(|cx| panel.read(cx).picker(MonitorPick::Role).unwrap());
    let member =
        h.cx.read(|cx| panel.read(cx).picker(MonitorPick::Member).unwrap());
    let mut main = h.main_window();

    // The role: typed, listed with its observed type, chosen with the keyboard.
    let focus = main.update(|_, cx| role.read(cx).focus_handle(cx));
    main.focus(&focus);
    main.cx.simulate_input("p");
    main.draw();
    assert!(main.update(|_, cx| role.read(cx).is_open()));
    assert_eq!(
        painted_rows(&mut main, &role),
        [("psu".to_owned(), Some("타입 supply".to_owned()))]
    );
    main.key("down");
    main.key("enter");
    assert!(!main.update(|_, cx| role.read(cx).is_open()));
    assert_eq!(
        main.update(|_, cx| role.read(cx).input().read(cx).value().to_owned()),
        "psu"
    );

    // The verb: the registry's verbs of `supply@1`, each with its effect class. The std pack of
    // the scratch product place is `제품 자리(미검증)`, no product pack the install list verified:
    // the bench guard takes a verb that does not put power on as `energize`, said beside the
    // declared class (FX-UI3, FR judgment 96 on the FX-MON request 2).
    click(&mut main, hbs_ui::text_selector("동사"));
    let focus = main.update(|_, cx| member.read(cx).focus_handle(cx));
    main.focus(&focus);
    main.cx.simulate_input("o");
    main.draw();
    let rows = painted_rows(&mut main, &member);
    assert_eq!(
        rows[..2],
        [
            ("on".to_owned(), Some("효과 등급 · energize".to_owned())),
            (
                "off".to_owned(),
                Some("효과 등급 · de_energize · 가드 energize".to_owned())
            ),
        ]
    );
    main.key("down");
    main.key("enter");
    assert_eq!(
        main.update(|_, cx| member.read(cx).input().read(cx).value().to_owned()),
        "on"
    );

    // Before sending: the class of `on`, drawn as a warning; the role's line has every verb's.
    main.draw();
    assert!(
        main.cx
            .debug_bounds("status:triangle-alert.svg:효과 등급 · energize")
            .is_some()
    );
    let form = main.update(|_, cx| panel.read(cx).manual_form().unwrap());
    assert_eq!(form.effect, Some(("효과 등급 · energize".into(), true)));
    let summary = form.summary.unwrap();
    assert!(summary.starts_with("psu · supply@1 · 읽기 "), "{summary}");
    for verb in [
        "set (setpoint · 가드 energize)",
        "on (energize)",
        "off (de_energize · 가드 energize)",
    ] {
        assert!(summary.contains(verb), "{summary}");
    }
    assert_eq!(form.unavailable, None);

    // Sending is the station's request, once, as before.
    click(&mut main, hbs_ui::text_selector("수동 요청"));
    let Some(BenchCall::Manual(sent, _answer)) = peer.next_call() else {
        panic!("expected one manual call")
    };
    assert_eq!(
        (sent.member.as_str(), sent.session, sent.revision),
        ("on", 7, 2)
    );
    assert!(peer.next_call().is_none());
    drop(main);
    drop(h);
    scratch.finish();
}
