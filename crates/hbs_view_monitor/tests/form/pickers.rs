//! The manual form's pickers and the effect class before sending (FR-UXB-18), windowless: a
//! station with the fixture bench peer (no device, no port), the demo registry, the panel drawn
//! in a test window.
use super::*;
use gpui::{TestAppContext, VisualTestContext};
use hbs_schema::EffectClass;
use hbs_station::{
    BenchChannel, BenchDevice, BenchEvidence, BenchObservation, BenchPhase, DeviceIdentity,
    DevicePhase, EvidenceSource, EvidenceSubject,
    fixtures::{BenchBarrier, BenchCall},
};
use hbs_ui::combobox::ComboBoxContent;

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

fn observation(
    evidence: Vec<BenchEvidence>,
    devices: Vec<BenchDevice>,
    channels: Vec<BenchChannel>,
) -> BenchObservation {
    BenchObservation {
        session: 8,
        revision: Some(3),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Armed),
        fingerprint: None,
        devices,
        channels,
        permit: None,
        evidence,
        detail: None,
    }
}

/// The roles of the open connection: `cooler` (`demo.fan`), `k1` (`relay`, safe position
/// `open`) and `k2` (`relay`, no safe position observed).
fn connected(bench: &mut hbs_station::BenchSnapshot) {
    bench.connection = Some(8);
    bench.observing = Some(8);
    bench.observation = Some(Arc::new(observation(
        vec![
            evidence(EvidenceKind::RoleType, "cooler", Some("demo.fan")),
            evidence(EvidenceKind::RoleType, "k1", Some("relay")),
            evidence(EvidenceKind::SafePosition, "k1", Some("open")),
            evidence(EvidenceKind::RoleType, "k2", Some("relay")),
        ],
        vec![],
        vec![],
    )));
}

fn open_panel(
    cx: &mut TestAppContext,
    lang: hbs_ui::UiLanguage,
    bench: impl FnOnce(&mut hbs_station::BenchSnapshot),
) -> (Entity<MonitorPanel>, &mut VisualTestContext, BenchBarrier) {
    cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
    let peer = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| {
        hbs_station::fixtures::attach_bench(s, 1, peer.clone(), cx);
        let mut state = (*s.snapshot()).clone();
        bench(&mut state.bench);
        hbs_station::fixtures::publish(s, state, cx);
    });
    let (panel, window) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(lang, cx));
        let mut p = MonitorPanel::new(look, 0, cx);
        p.bind(station.clone(), w, cx);
        p.set_inputs(
            Some(Arc::new(hbs_catalog::fixtures::demo_snapshot())),
            Some(std::path::Path::new("C:/example/records").into()),
            w,
            cx,
        );
        p.set_visible(true, w, cx);
        p
    });
    window.update(|w, _| w.activate_window());
    draw(window);
    (panel, window, peer)
}

fn draw(window: &mut VisualTestContext) {
    window.run_until_parked();
    window.update(|w, cx| w.draw(cx).clear(cx));
    window.run_until_parked();
}

/// Types `text` into the field as a caller would, through its input: the change reaches the
/// form through the picker's events.
fn set(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
    which: MonitorPick,
    text: &str,
) {
    window.update(|w, cx| {
        let edit = panel
            .read(cx)
            .form
            .as_ref()
            .unwrap()
            .field(which)
            .unwrap()
            .edit
            .clone();
        edit.update(cx, |e, cx| e.set_value(text, w, cx)).unwrap();
    });
    draw(window);
}

fn text(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
    which: MonitorPick,
) -> String {
    window.update(|_, cx| {
        panel
            .read(cx)
            .form
            .as_ref()
            .unwrap()
            .field(which)
            .unwrap()
            .text(cx)
            .to_owned()
    })
}

fn kind(window: &mut VisualTestContext, panel: &Entity<MonitorPanel>, kind: ManualKind) {
    window.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.form.as_mut().unwrap().kind = kind;
            p.rebuild_form(w, cx);
        })
    });
    draw(window);
}

/// What the picker's open list paints: its content and each painted row's name and detail.
fn shown(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
    which: MonitorPick,
) -> (ComboBoxContent, Vec<(String, Option<String>)>) {
    let combo = window.update(|_, cx| panel.read(cx).picker(which).unwrap());
    window.update(|_, cx| combo.update(cx, |c, cx| c.open(cx)));
    draw(window);
    let frame = window.update(|_, cx| combo.read(cx).frame());
    window.update(|_, cx| combo.update(cx, |c, cx| c.close(cx)));
    draw(window);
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
    (
        frame.content,
        rows.into_iter()
            .map(|(_, name, detail)| (name, detail))
            .collect(),
    )
}

fn rows(list: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    list.iter()
        .map(|(n, d)| (n.to_string(), d.map(str::to_owned)))
        .collect()
}

fn painted(window: &mut VisualTestContext, selector: String) -> bool {
    let selector: &'static str = Box::leak(selector.into_boxed_str());
    window.debug_bounds(selector).is_some()
}

fn form<R>(
    window: &mut VisualTestContext,
    panel: &Entity<MonitorPanel>,
    read: impl FnOnce(&Controls) -> R,
) -> R {
    window.update(|_, cx| read(panel.read(cx).form.as_ref().unwrap()))
}

/// FR-UXB-18, acceptance 1 and 2: the role picker lists the roles the connection observed with
/// their types, the member picker the type's level readings or its verbs, each with the effect
/// class the type declares for the role, and the summary line puts the class beside each verb.
/// `demo.fan` is of the pack `demo`, no product pack: the guard takes its verbs that do not put
/// power on as `energize`, said beside the declared class (FX-UI3). Catches a picker with no
/// list (the names typed by hand, as before), a member list of another kind or role, and verbs
/// listed without their classes.
#[gpui::test]
fn the_role_and_member_pickers_list_the_observed_roles_and_the_declared_members(
    cx: &mut TestAppContext,
) {
    let (panel, window, _peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    assert_eq!(
        shown(window, &panel, MonitorPick::Role),
        (
            ComboBoxContent::Candidates,
            rows(&[
                ("cooler", Some("타입 demo.fan")),
                ("k1", Some("타입 relay")),
                ("k2", Some("타입 relay")),
            ])
        )
    );
    set(window, &panel, MonitorPick::Role, "cooler");
    assert_eq!(
        shown(window, &panel, MonitorPick::Member),
        (
            ComboBoxContent::Candidates,
            rows(&[
                ("speed", Some("효과 등급 · observe")),
                ("state", Some("효과 등급 · observe")),
            ])
        )
    );
    kind(window, &panel, ManualKind::Invoke);
    assert_eq!(
        shown(window, &panel, MonitorPick::Member),
        (
            ComboBoxContent::Candidates,
            rows(&[
                ("set_speed", Some("효과 등급 · setpoint · 가드 energize")),
                ("start", Some("효과 등급 · energize")),
                ("stop", Some("효과 등급 · de_energize · 가드 energize")),
            ])
        )
    );
    let summary = form(window, &panel, |f| f.summary.clone()).unwrap();
    assert_eq!(
        summary.as_ref(),
        "cooler · demo.fan@1 · 읽기 speed, state · 동사 set_speed (setpoint · 가드 energize), start (energize), stop (de_energize · 가드 energize)"
    );
    assert!(painted(window, hbs_ui::text_selector(&summary)));
    set(window, &panel, MonitorPick::Role, "k1");
    assert_eq!(
        shown(window, &panel, MonitorPick::Member),
        (
            ComboBoxContent::Candidates,
            rows(&[
                ("close", Some("효과 등급 · energize")),
                ("open", Some("효과 등급 · de_energize")),
                ("pulse", Some("효과 등급 · energize")),
            ])
        )
    );
    // The search: the names that hold the typed text, the rest left out.
    set(window, &panel, MonitorPick::Member, "PU");
    assert_eq!(
        shown(window, &panel, MonitorPick::Member).1,
        rows(&[("pulse", Some("효과 등급 · energize"))])
    );
}

/// FR-UXB-18, acceptance 2 and 5: before [Manual request] the form shows the effect class of
/// what it would send, as a warning when it puts power on or is not known, as information
/// otherwise; a verb whose class depends on a safe position the observation does not give is
/// `알 수 없음`, never the safe side; the words are in the window's language. Sending is the
/// station's request as before. Catches the class hidden until after sending, an unknown class
/// drawn as a safe one, and a new confirmation or bypass in the send path.
#[gpui::test]
fn the_effect_class_is_seen_before_sending_and_warns_when_dangerous_or_unknown(
    cx: &mut TestAppContext,
) {
    let (panel, window, peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    set(window, &panel, MonitorPick::Role, "k1");
    kind(window, &panel, ManualKind::Invoke);
    assert_eq!(form(window, &panel, |f| f.effect.clone()), None);
    set(window, &panel, MonitorPick::Member, "close");
    assert_eq!(
        form(window, &panel, |f| f.effect.clone()),
        Some((
            names::Effect {
                declared: Some(EffectClass::Energize),
                guard: None,
            },
            "효과 등급 · energize".into()
        ))
    );
    assert!(painted(
        window,
        "status:triangle-alert.svg:효과 등급 · energize".into()
    ));
    set(window, &panel, MonitorPick::Member, "open");
    assert!(painted(
        window,
        "status:info.svg:효과 등급 · de_energize".into()
    ));
    assert!(!painted(
        window,
        "status:triangle-alert.svg:효과 등급 · energize".into()
    ));
    // The same verb on a role whose safe position the observation does not give.
    set(window, &panel, MonitorPick::Role, "k2");
    assert_eq!(
        form(window, &panel, |f| f.effect.clone()),
        Some((
            names::Effect {
                declared: None,
                guard: None,
            },
            "효과 등급 · 알 수 없음".into()
        ))
    );
    assert!(painted(
        window,
        "status:triangle-alert.svg:효과 등급 · 알 수 없음".into()
    ));
    assert!(
        form(window, &panel, |f| f.summary.clone())
            .unwrap()
            .ends_with("동사 close (알 수 없음), open (알 수 없음), pulse (energize)")
    );
    // A read observes.
    set(window, &panel, MonitorPick::Role, "cooler");
    kind(window, &panel, ManualKind::Read);
    set(window, &panel, MonitorPick::Member, "speed");
    assert!(painted(
        window,
        "status:info.svg:효과 등급 · observe".into()
    ));
    // The window's language.
    set(window, &panel, MonitorPick::Role, "k1");
    kind(window, &panel, ManualKind::Invoke);
    set(window, &panel, MonitorPick::Member, "close");
    window.update(|_, cx| {
        let look = panel.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    draw(window);
    assert!(painted(
        window,
        "status:triangle-alert.svg:Effect class · energize".into()
    ));
    assert!(
        form(window, &panel, |f| f.summary.clone())
            .unwrap()
            .ends_with("Verb close (energize), open (de_energize), pulse (energize)")
    );
    // Sending is unchanged: the request the form built goes to the station, nothing else.
    let req = form(window, &panel, |f| f.request.clone()).unwrap();
    window.update(|_, cx| panel.update(cx, |p, cx| p.submit(&req, cx)));
    let Some(BenchCall::Manual(sent, _answer)) = peer.next_call() else {
        panic!("expected one manual call")
    };
    assert_eq!((sent.member.as_str(), sent.revision), ("close", 3));
    assert!(matches!(&sent.target, ManualTarget::Role(r) if r == "k1"));
    assert!(peer.next_call().is_none());
}

/// FR-UXB-18, acceptance 3: a name in no list can still be typed; the list says it has no
/// candidates and the form refuses it with its reason, as before. Catches a picker that blocks
/// typed names or takes the first candidate in their place, and a refused name with an effect
/// class.
#[gpui::test]
fn a_name_in_no_list_is_refused_with_its_reason(cx: &mut TestAppContext) {
    let (panel, window, peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    set(window, &panel, MonitorPick::Role, "ghost");
    assert_eq!(
        shown(window, &panel, MonitorPick::Role),
        (ComboBoxContent::Empty, vec![])
    );
    assert_eq!(
        form(window, &panel, |f| f.request.clone().unwrap_err()).as_ref(),
        "쓸 수 없음(이 연결에서 역할의 타입 선언을 찾을 수 없음)"
    );
    assert_eq!(text(window, &panel, MonitorPick::Role), "ghost");
    set(window, &panel, MonitorPick::Role, "cooler");
    kind(window, &panel, ManualKind::Invoke);
    set(window, &panel, MonitorPick::Member, "fly");
    assert_eq!(
        shown(window, &panel, MonitorPick::Member),
        (ComboBoxContent::Empty, vec![])
    );
    assert_eq!(
        form(window, &panel, |f| f.request.clone().unwrap_err()).as_ref(),
        "쓸 수 없음(선언된 동사 없음)"
    );
    assert_eq!(form(window, &panel, |f| f.effect.clone()), None);
    assert!(!painted(
        window,
        "status:triangle-alert.svg:효과 등급 · 알 수 없음".into()
    ));
    assert!(peer.next_call().is_none());
}

/// FR-UXB-18 (the kit's combo box: search and keyboard): typing opens the list of the names that
/// hold the text; Down and Enter put the highlighted name in the field and close the list; the
/// member list follows the chosen role. Catches a list that does not open on typing, a choice
/// that leaves the field as typed, and a list left open over the form after a choice.
#[gpui::test]
fn a_name_is_chosen_with_the_keyboard(cx: &mut TestAppContext) {
    let (panel, window, _peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    let combo = window.update(|_, cx| panel.read(cx).picker(MonitorPick::Role).unwrap());
    window.update(|w, cx| w.focus(&combo.read(cx).focus_handle(cx), cx));
    draw(window);
    window.simulate_input("k");
    draw(window);
    let frame = window.update(|_, cx| combo.read(cx).frame());
    assert!(window.update(|_, cx| combo.read(cx).is_open()));
    assert_eq!(frame.content, ComboBoxContent::Candidates);
    assert_eq!(
        frame
            .rows
            .iter()
            .map(|r| (r.candidate.label.to_string(), r.candidate.matches.clone()))
            .collect::<Vec<_>>(),
        [
            ("k1".to_owned(), std::iter::once(0..1).collect::<Vec<_>>()),
            ("k2".to_owned(), std::iter::once(0..1).collect()),
        ]
    );
    window.simulate_keystrokes("down down enter");
    draw(window);
    assert!(!window.update(|_, cx| combo.read(cx).is_open()));
    assert_eq!(text(window, &panel, MonitorPick::Role), "k2");
    kind(window, &panel, ManualKind::Invoke);
    assert_eq!(
        shown(window, &panel, MonitorPick::Member).1[0],
        (
            "close".to_owned(),
            Some("효과 등급 · 알 수 없음".to_owned())
        )
    );
}

/// FR-UXB-18 for the direct selection: the device picker lists the bench file's devices the
/// preflight read (with their drivers) and the last opened bench showed, the endpoint and channel
/// pickers what that bench showed, narrowed by the device and endpoint named; the type picker
/// the registry's versions; the safe position picker the positions the named type declares. The
/// session role, a new name, has no picker. Catches a direct field left without a list, a list
/// not narrowed by the other fields, and positions of another type.
#[gpui::test]
fn the_direct_selection_picks_from_the_bench_files_the_last_bench_and_the_registry(
    cx: &mut TestAppContext,
) {
    let device = |name: &str, driver: Option<&str>| BenchDevice {
        device: name.into(),
        connection: name.into(),
        state: Known::Known(DevicePhase::Disconnected),
        identity: Known::Known(DeviceIdentity::Undeclared),
        unreadable_protection: None,
        unverified_safety: None,
        evidence: driver
            .map(|d| BenchEvidence {
                subject: EvidenceSubject::default(),
                source: Known::Known(EvidenceSource::BenchFile),
                ..evidence(EvidenceKind::Driver, "", Some(d))
            })
            .into_iter()
            .collect(),
    };
    let channel = |d: &str, e: &str, c: &str, role: Option<&str>| BenchChannel {
        device: d.into(),
        endpoint: e.into(),
        channel: c.into(),
        role: role.map(Into::into),
        outcome: None,
        detail: None,
    };
    let preflight = observation(
        vec![],
        vec![device("fan", Some("demo.fan_drv")), device("psu", None)],
        vec![],
    );
    let mut last = observation(
        vec![],
        vec![device("fan", None), device("psu", None)],
        vec![
            channel("fan", "ep1", "ep1", None),
            channel("psu", "out", "1", Some("main")),
            channel("psu", "out", "2", None),
        ],
    );
    last.closed = true;
    let (panel, window, _peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, |bench| {
        bench.preflight = Some(Arc::new(preflight));
        bench.observation = Some(Arc::new(last));
    });
    assert!(
        window
            .update(|_, cx| panel.read(cx).picker(MonitorPick::Device))
            .is_none()
    );
    window.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let look = p.look.clone();
            let tab = p.tab;
            p.form.as_mut().unwrap().direct = Some(direct::Direct::new(&look, tab + 16, w, cx));
            p.rebuild_form(w, cx);
        })
    });
    draw(window);
    assert_eq!(
        shown(window, &panel, MonitorPick::Device).1,
        rows(&[("fan", Some("드라이버 demo.fan_drv")), ("psu", None)])
    );
    assert_eq!(
        shown(window, &panel, MonitorPick::Endpoint).1,
        rows(&[("ep1", Some("장비 fan")), ("out", Some("장비 psu"))])
    );
    set(window, &panel, MonitorPick::Device, "psu");
    assert_eq!(
        shown(window, &panel, MonitorPick::Endpoint).1,
        rows(&[("out", Some("장비 psu"))])
    );
    set(window, &panel, MonitorPick::Endpoint, "out");
    assert_eq!(
        shown(window, &panel, MonitorPick::Channel).1,
        rows(&[("1", Some("psu.out · 역할 main")), ("2", Some("psu.out"))])
    );
    let registry: Vec<String> = hbs_catalog::fixtures::demo_snapshot()
        .registry
        .types()
        .iter()
        .map(|t| t.id.to_string())
        .collect();
    let offered = form(window, &panel, |f| {
        f.field(MonitorPick::TypeVersion)
            .unwrap()
            .pick
            .as_ref()
            .unwrap()
            .offered
            .clone()
            .unwrap()
            .1
    });
    assert_eq!(
        offered
            .iter()
            .map(|c| c.label.to_string())
            .collect::<Vec<_>>(),
        registry
    );
    let (content, painted_types) = shown(window, &panel, MonitorPick::TypeVersion);
    assert_eq!(content, ComboBoxContent::Candidates);
    assert_eq!(painted_types[0].0, registry[0]);
    set(window, &panel, MonitorPick::TypeVersion, "relay@1");
    assert_eq!(
        shown(window, &panel, MonitorPick::SafePosition).1,
        rows(&[("open", None), ("closed", None)])
    );
    set(window, &panel, MonitorPick::TypeVersion, "demo.fan@1");
    assert_eq!(
        shown(window, &panel, MonitorPick::SafePosition),
        (ComboBoxContent::Empty, vec![])
    );
}

/// FX-UI3 (FR judgment 96 on the FX-MON request 2), through the panel: before [Manual request]
/// a verb of `demo.fan` (the pack `demo`, no product pack) shows its declared class with the
/// class the guard takes it as on the bench, `setpoint · 가드 energize`, as a warning, in the
/// window's language. A verb of the product type `relay` keeps its declared class alone. Catches
/// the line of before FX-UI3 (`효과 등급 · setpoint` as information, while the guard takes the
/// call as `energize`).
#[gpui::test]
fn the_effect_line_says_the_guards_class_beside_the_declared_one(cx: &mut TestAppContext) {
    let (panel, window, _peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    set(window, &panel, MonitorPick::Role, "cooler");
    kind(window, &panel, ManualKind::Invoke);
    set(window, &panel, MonitorPick::Member, "set_speed");
    assert!(painted(
        window,
        "status:triangle-alert.svg:효과 등급 · setpoint · 가드 energize".into()
    ));
    let frame = window.update(|_, cx| panel.read(cx).manual_form());
    assert_eq!(
        frame.and_then(|f| f.effect),
        Some(("효과 등급 · setpoint · 가드 energize".into(), true))
    );
    window.update(|_, cx| {
        let look = panel.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    draw(window);
    assert!(painted(
        window,
        "status:triangle-alert.svg:Effect class · setpoint · Guard energize".into()
    ));
    set(window, &panel, MonitorPick::Role, "k1");
    set(window, &panel, MonitorPick::Member, "open");
    assert!(painted(
        window,
        "status:info.svg:Effect class · de_energize".into()
    ));
}

/// Review I9 (ACC-7.25): the panel's refusal of a manual request that no longer matches the
/// form stays after the window's language changes and is drawn in the new language, the old
/// words gone. Catches the panel keeping its message as a string of the event's language again.
#[gpui::test]
fn a_refused_request_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let (panel, window, peer) = open_panel(cx, hbs_ui::UiLanguage::Korean, connected);
    set(window, &panel, MonitorPick::Role, "cooler");
    kind(window, &panel, ManualKind::Invoke);
    set(window, &panel, MonitorPick::Member, "set_speed");
    window.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let edit = p.form.as_ref().unwrap().params[0].1.edit.clone();
            edit.update(cx, |e, cx| e.set_value("850 rpm", w, cx))
                .unwrap();
            p.rebuild_form(w, cx);
        })
    });
    draw(window);
    let current = form(window, &panel, |f| f.request.clone().unwrap());
    let mut changed = (*current).clone();
    changed.revision += 1;
    window.update(|_, cx| panel.update(cx, |p, cx| p.submit(&Arc::new(changed), cx)));
    draw(window);
    assert!(peer.next_call().is_none());
    let korean = "수동 요청 입력 또는 연결 판이 바뀜";
    let english = "Manual input or connection revision changed";
    assert!(painted(window, hbs_ui::text_selector(korean)));
    window.update(|_, cx| {
        let look = panel.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    draw(window);
    assert!(painted(window, hbs_ui::text_selector(english)));
    assert!(!painted(window, hbs_ui::text_selector(korean)));
}
