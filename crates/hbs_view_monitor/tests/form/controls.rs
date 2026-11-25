use super::*;
use gpui::TestAppContext;
use hbs_station::{
    BenchEvidence, BenchObservation, BenchPhase, EvidenceSource, EvidenceSubject,
    fixtures::{BenchBarrier, BenchCall},
};

#[gpui::test]
fn typed_verb_uses_the_current_revision_and_an_old_button_cannot_send(cx: &mut TestAppContext) {
    let peer = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| {
        hbs_station::fixtures::attach_bench(s, 1, peer.clone(), cx);
        let mut state = (*s.snapshot()).clone();
        state.bench.connection = Some(8);
        state.bench.observing = Some(8);
        state.bench.observation = Some(Arc::new(BenchObservation {
            session: 8,
            revision: Some(3),
            closed: false,
            idle_time: None,
            state: Known::Known(BenchPhase::Armed),
            fingerprint: None,
            devices: vec![],
            channels: vec![],
            permit: None,
            detail: None,
            evidence: vec![BenchEvidence {
                unavailable: None,
                kind: Known::Known(EvidenceKind::RoleType),
                source: Known::Known(EvidenceSource::Profile),
                subject: EvidenceSubject {
                    role: Some("cooler".into()),
                    ..Default::default()
                },
                requested: Some(EvidenceValue::Text("demo.fan".into())),
                observed: None,
                origin: None,
                clock: None,
                detail: None,
            }],
        }));
        hbs_station::fixtures::publish(s, state, cx);
    });
    let (panel, window) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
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
    window.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let f = p.form.as_mut().unwrap();
            f.kind = ManualKind::Invoke;
            f.role
                .edit
                .update(cx, |e, cx| e.set_value("cooler", w, cx))
                .unwrap();
            f.member
                .edit
                .update(cx, |e, cx| e.set_value("set_speed", w, cx))
                .unwrap();
            p.rebuild_form(w, cx);
            let f = p.form.as_mut().unwrap();
            assert_eq!(f.params.len(), 1);
            assert!(f.request.is_err());
            f.params[0]
                .1
                .edit
                .update(cx, |e, cx| e.set_value("12 V", w, cx))
                .unwrap();
            p.rebuild_form(w, cx);
            assert!(p.form.as_ref().unwrap().request.is_err());
            p.form.as_mut().unwrap().params[0]
                .1
                .edit
                .update(cx, |e, cx| e.set_value("850 rpm", w, cx))
                .unwrap();
            p.rebuild_form(w, cx);
        })
    });
    window.run_until_parked();
    let old = window.update(|_, cx| {
        panel
            .read(cx)
            .form
            .as_ref()
            .unwrap()
            .request
            .clone()
            .unwrap()
    });
    assert!(matches!(&old.target,ManualTarget::Role(r) if r=="cooler"));
    assert_eq!((old.session, old.revision), (8, 3));
    assert_eq!(old.args[0].0, "speed");
    assert_eq!(old.args[0].1.unit.as_deref(), Some("rpm"));
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            Arc::make_mut(state.bench.observation.as_mut().unwrap()).revision = Some(4);
            hbs_station::fixtures::publish(s, state, cx);
        })
    });
    window.run_until_parked();
    window.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.submit(&old, cx);
            assert!(peer.next_call().is_none());
            let next = p.form.as_ref().unwrap().request.clone().unwrap();
            p.submit(&next, cx);
        })
    });
    let Some(BenchCall::Manual(sent, _answer)) = peer.next_call() else {
        panic!("expected one manual call")
    };
    assert_eq!(sent.revision, 4);
    assert_eq!(sent.member, "set_speed");
    assert_eq!(sent.args, old.args);
    assert!(peer.next_call().is_none());
    window.update(|_, cx| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.bench.pending = None;
            Arc::make_mut(state.bench.observation.as_mut().unwrap()).state =
                Known::Known(BenchPhase::Disarmed);
            hbs_station::fixtures::publish(s, state, cx);
        });
    });
    window.run_until_parked();
    window.update(|_, cx| {
        let form = panel.read(cx).form.as_ref().unwrap();
        assert_eq!(
            form.request.as_ref().unwrap_err().as_ref(),
            "쓸 수 없음(무장 또는 일시 정지 확인 필요)"
        );
    });
}

/// FR-UXB-10: the manual form's bench state is drawn with an icon beside its words, the icon
/// following the state. Catches the words drawn alone, and one icon for an armed bench and a
/// bench confirmed safe.
#[gpui::test]
fn the_form_bench_state_has_the_icon_of_its_state(cx: &mut TestAppContext) {
    let peer = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    let publish = |station: &gpui::Entity<Station>, phase, cx: &mut gpui::App| {
        station.update(cx, |s, cx| {
            let mut state = (*s.snapshot()).clone();
            state.bench.connection = Some(8);
            state.bench.observing = Some(8);
            state.bench.observation = Some(Arc::new(BenchObservation {
                session: 8,
                revision: Some(3),
                closed: false,
                idle_time: None,
                state: Known::Known(phase),
                fingerprint: None,
                devices: vec![],
                channels: vec![],
                permit: None,
                detail: None,
                evidence: vec![],
            }));
            hbs_station::fixtures::publish(s, state, cx);
        })
    };
    station.update(cx, |s, cx| {
        hbs_station::fixtures::attach_bench(s, 1, peer.clone(), cx)
    });
    cx.update(|cx| publish(&station, BenchPhase::Armed, cx));
    let (panel, window) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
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
    for (phase, selector) in [
        (BenchPhase::Armed, "status:triangle-alert.svg:무장됨"),
        (
            BenchPhase::SafeConfirmed,
            "status:circle-check.svg:안전(확인됨)",
        ),
    ] {
        window.update(|w, cx| {
            publish(&station, phase, cx);
            panel.update(cx, |p, cx| p.rebuild_form(w, cx));
        });
        window.run_until_parked();
        window.update(|w, cx| w.draw(cx).clear(cx));
        assert!(window.debug_bounds(selector).is_some(), "{selector}");
    }
}

/// FX-UI2d (the third rule of the one-language device): a value the wire cannot carry is said
/// in the window's language, with the codec's fault as its spelling, for a typed argument and
/// for a limit of the direct form. Catches the codec's English `Display` in the Korean words
/// (`voltage · a kind of value this version does not know`), as before FX-UI2d.
#[test]
fn a_value_the_wire_cannot_carry_is_said_in_the_windows_language() {
    #[derive(Debug)]
    struct Fault;
    assert_eq!(
        unsendable(hbs_ui::UiLanguage::Korean, "voltage", &Fault),
        "voltage · 보낼 수 없는 값(Fault)"
    );
    assert_eq!(
        unsendable(hbs_ui::UiLanguage::English, "voltage", &Fault),
        "voltage · Value cannot be sent (Fault)"
    );
}
