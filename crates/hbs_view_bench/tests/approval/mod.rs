use super::*;
use gpui::{Focusable, Modifiers, TestAppContext, VisualTestContext, px, size};
use hbs_station::{
    BenchChannel, BenchDevice, DeviceIdentity, DevicePhase,
    fixtures::{BenchBarrier, BenchCall, attach_bench, publish},
};

struct Host {
    dialog: Entity<ApprovalDialog>,
}
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        self.dialog.clone()
    }
}
fn report(phase: BenchPhase) -> BenchObservation {
    let devices = [("supply", true, false), ("switch", false, true)]
        .into_iter()
        .map(|(name, a, b)| BenchDevice {
            device: name.into(),
            connection: name.into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Undeclared),
            unreadable_protection: Some(a),
            unverified_safety: Some(b),
            evidence: vec![],
        })
        .collect();
    let channels = ["supply", "switch"]
        .into_iter()
        .map(|name| BenchChannel {
            device: name.into(),
            endpoint: "out".into(),
            channel: "1".into(),
            role: Some(name.into()),
            outcome: None,
            detail: None,
        })
        .collect();
    BenchObservation {
        idle_time: None,
        session: 4,
        revision: Some(2),
        closed: false,
        state: Known::Known(phase),
        fingerprint: Some("a".repeat(64)),
        devices,
        channels,
        permit: None,
        detail: None,
        evidence: vec![BenchEvidence {
            unavailable: None,
            kind: Known::Known(hbs_station::EvidenceKind::RoleLimit),
            source: Known::Known(hbs_station::EvidenceSource::Profile),
            subject: hbs_station::EvidenceSubject {
                profile: Some("parent".into()),
                name: Some("voltage".into()),
                ..Default::default()
            },
            origin: None,
            clock: None,
            requested: Some(hbs_station::EvidenceValue::Quantity {
                value: hbs_schema::Decimal::parse("16")
                    .unwrap_or_else(|e| panic!("fixture quantity: {e:?}")),
                unit: "V".into(),
            }),
            observed: None,
            detail: None,
        }],
    }
}
/// The fixed clock of the dialogs these tests open, in UTC seconds.
const NOW: i64 = 1_764_000_000;
fn show(
    cx: &mut TestAppContext,
    mode: ApprovalPurpose,
) -> (
    VisualTestContext,
    Entity<ApprovalDialog>,
    Entity<Station>,
    BenchBarrier,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let peer = BenchBarrier::default();
    station.update(cx, |s, cx| {
        attach_bench(s, 4, peer.clone(), cx);
        let mut snap = (*s.snapshot()).clone();
        snap.bench.connection = Some(4);
        let mut observation = report(if mode == ApprovalPurpose::Arm {
            BenchPhase::Disarmed
        } else {
            BenchPhase::Armed
        });
        if mode == ApprovalPurpose::Permit {
            for device in &mut observation.devices {
                device.unreadable_protection = Some(false);
                device.unverified_safety = Some(false);
            }
        }
        snap.bench.observation = Some(Arc::new(observation));
        publish(s, snap, cx);
    });
    let w = cx.open_window(size(px(850.), px(680.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let dialog = ApprovalDialog::open(station.clone(), mode, look.clone(), w, cx)
            .unwrap_or_else(|e| panic!("{e:?}"));
        // A fixed UTC clock: 2025-11-24 16:00:00 UTC.
        dialog.update(cx, |d, _| d.clock = || NOW);
        w.focus(&dialog.focus_handle(cx), cx);
        Host { dialog }
    });
    let root = w.root(cx).unwrap_or_else(|e| panic!("{e}"));
    let mut v = VisualTestContext::from_window(w.into(), cx);
    v.run_until_parked();
    let dialog = v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let host = root.read(cx);
        assert!(host.dialog.focus_handle(cx).is_focused(w));
        let frame = host.dialog.read(cx).frame(cx);
        assert!(
            frame
                .rows
                .iter()
                .any(|r| r.label.as_deref() == Some("역할 한계 · voltage")
                    && r.detail.as_deref().is_some_and(|s| s.contains("DUT parent")
                        && s.contains("16 V")
                        && s.contains("관찰 알 수 없음")))
        );
        host.dialog.clone()
    });
    (v, dialog, station, peer)
}
fn toggle(
    v: &mut VisualTestContext,
    dialog: &Entity<ApprovalDialog>,
    action: Exception,
    device: &str,
) {
    v.update(|_, cx| {
        let d = dialog.read(cx);
        let id = d
            .rows
            .as_ref()
            .and_then(|rows| {
                rows.items
                    .iter()
                    .find(|(_, target, _)| target.as_ref() == Some(&(action, device.to_owned())))
                    .map(|(r, _, _)| r.id.clone())
            })
            .unwrap_or_else(|| panic!("missing exception"));
        d.tree
            .clone()
            .update(cx, |_, cx| cx.emit(TreeEvent::Activated { id }));
    });
    v.run_until_parked();
}
#[gpui::test]
fn independent_device_choices_and_cancel_never_send_arming_for_an_unreviewed_device(
    cx: &mut TestAppContext,
) {
    let (mut v, d, _, peer) = show(cx, ApprovalPurpose::Arm);
    v.update(|_, cx| {
        d.update(cx, |s, cx| {
            s.answer(0, cx).unwrap();
            assert!(s.answer(1, cx).is_err());
        })
    });
    assert!(peer.next_call().is_none());
    toggle(&mut v, &d, Exception::Safety, "switch");
    v.update(|_, cx| assert!(d.update(cx, |s, cx| s.answer(1, cx)).is_err()));
    assert!(peer.next_call().is_none());
    toggle(&mut v, &d, Exception::Protection, "supply");
    v.update(|_, cx| d.update(cx, |s, cx| s.answer(1, cx)).unwrap());
    let Some(BenchCall::Arm(request, _reply)) = peer.next_call() else {
        panic!("missing human request")
    };
    assert_eq!(
        (
            request.session,
            request.fingerprint,
            request.unreadable_protection,
            request.unverified_safety
        ),
        (
            4,
            "a".repeat(64),
            vec!["supply".into()],
            vec!["switch".into()]
        )
    );
    assert!(peer.next_call().is_none());
}
#[gpui::test]
fn permit_requires_an_expiry_keeps_the_watchdog_exception_explicit_and_rejects_stale_review(
    cx: &mut TestAppContext,
) {
    let (mut v, d, station, peer) = show(cx, ApprovalPurpose::Permit);
    // Hours from now, not UTC seconds: seconds or milliseconds typed by mistake, zero and a
    // negative number are refused before anything is sent (FR-UXB-8).
    for typed in ["", "0", "-3", "1.5", "8785", "4102444800"] {
        v.update(|w, cx| {
            d.update(cx, |s, cx| {
                s.expiration
                    .update(cx, |i, cx| i.set_value(typed, w, cx))
                    .unwrap();
                assert!(
                    s.answer(1, cx)
                        .is_err_and(|e| e.korean.contains("만료 · 쓸 수 없음")),
                    "{typed:?}"
                );
            })
        });
    }
    assert!(peer.next_call().is_none());
    v.update(|w, cx| {
        d.update(cx, |s, cx| {
            s.expiration
                .update(cx, |i, cx| i.set_value("24", w, cx))
                .unwrap();
        })
    });
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    // The time it will expire is shown before it is issued, with the seconds that are sent.
    assert!(
        v.debug_bounds("text:만료 시각 · 2025-11-25 16:00:00 UTC · UTC 초 1764086400")
            .is_some()
    );
    v.update(|w, cx| {
        d.update(cx, |s, cx| {
            s.bundle
                .update(cx, |i, cx| i.set_value(&"b".repeat(64), w, cx))
                .unwrap();
            s.answer(1, cx).unwrap();
        })
    });
    let Some(BenchCall::IssuePermit(request, reply)) = peer.next_call() else {
        panic!("missing permit request")
    };
    assert_eq!(request.without_watchdog, None);
    assert_eq!(
        (request.expires_utc, request.test_bundle),
        (NOW + 24 * 3_600, Some("b".repeat(64)))
    );
    let mut changed = report(BenchPhase::Armed);
    changed.revision = Some(5);
    changed.permit = Some("example".into());
    assert!(reply.send(Ok(changed)).is_ok());
    v.run_until_parked();
    v.update(|_, cx| assert!(d.update(cx, |s, cx| s.answer(1, cx)).is_err()));
    assert!(peer.next_call().is_none());
    assert_eq!(
        station.read_with(cx, |s, _| s
            .snapshot()
            .bench
            .observation
            .as_ref()
            .unwrap()
            .revision),
        Some(5)
    );
    // The id the engine's reply named is kept for the screen and the command line (FR-GAP-1).
    assert_eq!(
        station.read_with(cx, |s, _| s.snapshot().bench.permits.to_vec()),
        [hbs_station::IssuedPermit {
            id: "example".into(),
            session: 4,
            expires_utc: NOW + 24 * 3_600,
            test_bundle: Some("b".repeat(64)),
            without_watchdog: false,
        }]
    );
}

mod live;

/// Runs the pending row projection and draws a frame.
fn redraw(v: &mut VisualTestContext) {
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
}

/// The detail of the painted evidence row named `label`.
fn detail(
    v: &mut VisualTestContext,
    dialog: &Entity<ApprovalDialog>,
    label: &str,
) -> Option<String> {
    v.update(|_, cx| {
        dialog
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .find(|row| row.label.as_deref() == Some(label))
            .and_then(|row| row.detail.as_deref().map(str::to_owned))
    })
}

/// A press at the centre of what the last frame drew with `selector`.
fn press(v: &mut VisualTestContext, selector: &'static str) {
    let Some(place) = v.debug_bounds(selector) else {
        panic!("{selector} was not painted")
    };
    v.simulate_click(place.center(), Modifiers::none());
    redraw(v);
}

/// Package AIC-TGL: catches a device approval or the watchdog exception drawn as a mark in its
/// words instead of the kit's toggle, a toggle in another state than the person's choice, and a
/// press on a toggle that does not turn its own choice over (or turns another). The rows keep
/// their words without the marks (`승인`, `승인 안 함`) and the exception its name.
#[gpui::test]
fn the_device_approvals_and_the_watchdog_exception_are_the_kits_toggles(cx: &mut TestAppContext) {
    let (mut v, d, _, peer) = show(cx, ApprovalPurpose::Arm);
    let supply = "supply · 설정값을 확인할 수 없음";
    let switch = "switch · 안전·EOF 검증 없음";
    assert_eq!(detail(&mut v, &d, supply).as_deref(), Some("승인 안 함"));
    assert_eq!(detail(&mut v, &d, switch).as_deref(), Some("승인 안 함"));
    assert!(
        v.debug_bounds("toggle:off:switch · 안전·EOF 검증 없음")
            .is_some()
    );
    // A press on a row's switch turns that exception over, and only it.
    press(&mut v, "toggle:off:supply · 설정값을 확인할 수 없음");
    v.update(|_, cx| {
        let checks: Vec<_> = d.read(cx).checks.iter().cloned().collect();
        assert_eq!(checks, [(Exception::Protection, "supply".to_owned())]);
    });
    assert_eq!(detail(&mut v, &d, supply).as_deref(), Some("승인"));
    assert!(
        v.debug_bounds("toggle:on:supply · 설정값을 확인할 수 없음")
            .is_some()
    );
    assert!(
        v.debug_bounds("toggle:off:switch · 안전·EOF 검증 없음")
            .is_some()
    );
    press(&mut v, "toggle:on:supply · 설정값을 확인할 수 없음");
    v.update(|_, cx| assert!(d.read(cx).checks.is_empty()));
    assert!(
        v.debug_bounds("toggle:off:supply · 설정값을 확인할 수 없음")
            .is_some()
    );
    assert!(peer.next_call().is_none(), "a toggle sends nothing");

    let (mut v, d, _, peer) = show(cx, ApprovalPurpose::Permit);
    assert!(
        v.debug_bounds("toggle:off:워치독 없는 무인 실행 허용")
            .is_some()
    );
    press(&mut v, "text:워치독 없는 무인 실행 허용");
    v.update(|_, cx| assert!(d.read(cx).without_watchdog));
    assert!(
        v.debug_bounds("toggle:on:워치독 없는 무인 실행 허용")
            .is_some()
    );
    press(&mut v, "text:워치독 없는 무인 실행 허용");
    v.update(|_, cx| assert!(!d.read(cx).without_watchdog));
    assert!(peer.next_call().is_none(), "a toggle sends nothing");
}

#[gpui::test]
fn keyboard_reaches_device_exception_then_expiry_and_both_form_actions(cx: &mut TestAppContext) {
    let (mut v, dialog, station, peer) = show(cx, ApprovalPurpose::Arm);
    for expected in [
        "소프트웨어는 비상 정지가 아니다.",
        "호스트가 멈추거나 프로세스 트리가 강제 종료되면 계측기 워치독과 OVP/OCP만 동작한다.",
    ] {
        assert!(v.debug_bounds(expected).is_some(), "missing {expected}");
    }
    v.simulate_keystrokes("tab home down down enter");
    v.run_until_parked();
    v.update(|_, cx| {
        assert!(
            dialog
                .read(cx)
                .checks
                .contains(&(Exception::Protection, "supply".into()))
        )
    });
    v.update(|w, cx| {
        station.update(cx, |s, cx| {
            let mut snap = (*s.snapshot()).clone();
            snap.bench.observation = Some(Arc::new(report(BenchPhase::Armed)));
            publish(s, snap, cx);
        });
        let look = dialog.read(cx).look.clone();
        let reviewed =
            ApprovalDialog::open(station.clone(), ApprovalPurpose::Permit, look, w, cx).unwrap();
        let refusal = reviewed
            .read(cx)
            .permit_reason(hbs_ui::UiLanguage::Korean)
            .unwrap();
        assert!(refusal.contains("supply") && refusal.contains("보호 되읽기"));
        assert!(reviewed.update(cx, |d, cx| d.answer(1, cx)).is_err());
    });
    assert!(peer.next_call().is_none());
    let (mut v, dialog, _, peer) = show(cx, ApprovalPurpose::Permit);
    v.simulate_keystrokes("tab tab");
    v.update(|w, cx| assert!(dialog.read(cx).expiration.focus_handle(cx).is_focused(w)));
    v.simulate_keystrokes("shift-tab tab tab tab space tab");
    v.update(|w, cx| {
        let d = dialog.read(cx);
        assert!(d.without_watchdog && d.confirm.is_focused(w));
    });
    v.simulate_keystrokes("enter");
    v.update(|_, cx| {
        assert!(
            dialog
                .read(cx)
                .message
                .as_ref()
                .is_some_and(|m| m.korean.contains("만료 · 쓸 수 없음"))
        )
    });
    v.simulate_keystrokes("tab");
    v.update(|w, cx| assert!(dialog.read(cx).cancel.is_focused(w)));
    assert!(peer.next_call().is_none());
    let closed = Rc::new(std::cell::Cell::new(0));
    let count = closed.clone();
    v.update(|_, cx| {
        cx.subscribe(&dialog, move |_, _: &ApprovalClosed, _| {
            count.set(count.get() + 1)
        })
        .detach()
    });
    v.simulate_keystrokes("enter");
    assert_eq!(closed.get(), 1);
    v.simulate_keystrokes("tab tab escape");
    assert_eq!(closed.get(), 2);
    assert!(peer.next_call().is_none());
    v.simulate_keystrokes("4 8 tab tab tab enter");
    let Some(BenchCall::IssuePermit(permit, _)) = peer.next_call() else {
        panic!("keyboard confirmation did not request a permit");
    };
    assert_eq!(
        (permit.expires_utc, permit.without_watchdog),
        (NOW + 48 * 3_600, Some(true))
    );
    assert_eq!(closed.get(), 3);
}

#[test]
fn utc_text_is_the_civil_date_of_the_seconds() {
    for (seconds, text) in [
        (0, "1970-01-01 00:00:00 UTC"),
        (951_782_400, "2000-02-29 00:00:00 UTC"),
        (1_764_086_400, "2025-11-25 16:00:00 UTC"),
        (4_102_444_800, "2100-01-01 00:00:00 UTC"),
        (-1, "1969-12-31 23:59:59 UTC"),
    ] {
        assert_eq!(utc_text(seconds), text, "{seconds}");
    }
}
#[gpui::test]
fn the_current_tests_bundle_is_offered_and_fills_the_field_or_says_why_not(
    cx: &mut TestAppContext,
) {
    let (mut v, d, _, peer) = show(cx, ApprovalPurpose::Permit);
    let digest = hbs_schema::Digest::new(&format!("sha256:{}", "c".repeat(64))).unwrap();
    v.update(|_, cx| {
        d.update(cx, |s, cx| {
            s.offer_test_bundle(
                Ok((std::path::Path::new("C:/EXAMPLE/smoke.hbt").into(), digest)),
                cx,
            )
        })
    });
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    // Tab from the bundle field reaches the offer; Enter fills the field with the digest.
    v.update(|w, cx| {
        let bundle = d.read(cx).bundle.focus_handle(cx);
        w.focus(&bundle, cx);
    });
    v.simulate_keystrokes("tab enter");
    v.update(|_, cx| assert_eq!(d.read(cx).bundle.read(cx).value(), "c".repeat(64)));
    v.update(|_, cx| {
        d.update(cx, |s, cx| {
            s.offer_test_bundle(
                Err(LocalizedText {
                    english: "Not a test file".into(),
                    korean: "테스트 파일이 아님".into(),
                }),
                cx,
            )
        })
    });
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        v.debug_bounds("text:지금 테스트의 입력 · 쓸 수 없음(테스트 파일이 아님)")
            .is_some()
    );
    assert!(peer.next_call().is_none());
}

/// FX-UI2d (FR-UXB-13, the evidence tree's share): Ctrl+C on the arming evidence tree copies the
/// chosen row's words, its label and its detail. The kit's tree takes the key since FX-UI1b;
/// this keeps the dialog's tree one that copies (it must hold the focus and the row's words).
#[gpui::test]
fn ctrl_c_copies_the_chosen_evidence_row(cx: &mut TestAppContext) {
    let (mut v, d, _, _) = show(cx, ApprovalPurpose::Arm);
    let (tree, row) = v.update(|w, cx| {
        let frame = d.read(cx).frame(cx);
        let row = frame
            .rows
            .iter()
            .find(|r| r.label.as_deref() == Some("역할 한계 · voltage"))
            .cloned()
            .unwrap_or_else(|| panic!("no evidence row"));
        let tree = d.read(cx).tree.clone();
        tree.update(cx, |tree, cx| tree.select(&row.index.to_string(), cx))
            .unwrap_or_else(|e| panic!("{e:?}"));
        w.focus(&tree.focus_handle(cx), cx);
        (tree, row)
    });
    v.run_until_parked();
    assert!(v.update(|w, cx| tree.focus_handle(cx).is_focused(w)));
    v.simulate_keystrokes("ctrl-c");
    let copied = v.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(
        copied,
        Some(format!(
            "역할 한계 · voltage · {}",
            row.detail.as_deref().unwrap_or_default()
        ))
    );
}

/// Package LB-G (ADR 0057; `hbs_view_bench.md` "P2-C"): in the arming dialog a device's address
/// row and each of its expected identity rows carry the layer the engine names for the value
/// (`벤치 로컬 층` or `벤치 파일`, the evidence's source), and the address row of a device neither
/// layer gives one says `쓸 수 없음(주소 없음)`. Catches a layer word dropped or swapped, and a
/// device without an address shown with an address or without its reason.
#[test]
fn the_arming_dialogs_address_and_identity_rows_say_their_layer() {
    use hbs_station::{EvidenceAbsence, EvidenceKind, EvidenceSource, EvidenceValue};
    let fact = |kind, source, name: Option<&str>, requested: Option<&str>| BenchEvidence {
        unavailable: None,
        kind: Known::Known(kind),
        source: Known::Known(source),
        subject: hbs_station::EvidenceSubject {
            name: name.map(str::to_owned),
            ..Default::default()
        },
        origin: None,
        clock: None,
        requested: requested.map(|v| EvidenceValue::Text(v.into())),
        observed: None,
        detail: None,
    };
    let mut observation = report(BenchPhase::Disarmed);
    observation.devices[0].evidence = vec![
        fact(
            EvidenceKind::Address,
            EvidenceSource::BenchLocal,
            None,
            Some("tcp:192.0.2.10:5555"),
        ),
        fact(
            EvidenceKind::IdentityField,
            EvidenceSource::BenchLocal,
            Some("serial"),
            Some("EXAMPLE0101"),
        ),
        fact(
            EvidenceKind::IdentityField,
            EvidenceSource::BenchFile,
            Some("model"),
            Some("EXAMPLE-MODEL"),
        ),
    ];
    let mut none = fact(EvidenceKind::Address, EvidenceSource::BenchFile, None, None);
    none.unavailable = Some(Known::Known(EvidenceAbsence::NoAddress));
    observation.devices[1].evidence = vec![none];
    let rows = Rows::build(hbs_ui::UiLanguage::Korean, &observation, None);
    let shown: Vec<(String, String)> = rows
        .items
        .iter()
        .map(|(row, _, _)| {
            (
                row.label.to_string(),
                row.detail.as_deref().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    for (label, detail) in [
        (
            "supply · 주소",
            "벤치 로컬 층 · 요청 tcp:192.0.2.10:5555 · 관찰 알 수 없음",
        ),
        (
            "supply · 장비 신원 · serial",
            "벤치 로컬 층 · 요청 EXAMPLE0101 · 관찰 알 수 없음",
        ),
        (
            "supply · 장비 신원 · model",
            "벤치 파일 · 요청 EXAMPLE-MODEL · 관찰 알 수 없음",
        ),
        (
            "switch · 주소",
            "벤치 파일 · 관찰 알 수 없음 · 쓸 수 없음(주소 없음)",
        ),
    ] {
        assert!(
            shown.contains(&(label.to_owned(), detail.to_owned())),
            "{label}: {shown:?}"
        );
    }
}

/// Review I9 (ACC-7.25): the permit dialog's refusal of a press, the reason of the expiry typed
/// and the reason no current test's inputs are offered stay after the window's language changes
/// and are drawn in the new language, the old words gone. Catches the dialog keeping any of the
/// three as a string of the event's language again.
#[gpui::test]
fn the_permit_dialog_keeps_its_reasons_across_a_change_of_language(cx: &mut TestAppContext) {
    let (mut v, d, _, peer) = show(cx, ApprovalPurpose::Permit);
    v.update(|w, cx| {
        d.update(cx, |s, cx| {
            s.expiration
                .update(cx, |i, cx| i.set_value("48", w, cx))
                .unwrap();
            s.bundle
                .update(cx, |i, cx| i.set_value("zz", w, cx))
                .unwrap();
            s.choose(1, cx);
            s.expiration
                .update(cx, |i, cx| i.set_value("0", w, cx))
                .unwrap();
            s.offer_test_bundle(
                Err(LocalizedText {
                    english: "Not a test file".into(),
                    korean: "테스트 파일이 아님".into(),
                }),
                cx,
            );
        })
    });
    redraw(&mut v);
    let korean = [
        "테스트 묶음 SHA-256 형식".to_owned(),
        format!("만료 · 쓸 수 없음(1부터 {PERMIT_HOURS_MAX}까지의 정수 시간)"),
        "지금 테스트의 입력 · 쓸 수 없음(테스트 파일이 아님)".to_owned(),
    ];
    let english = [
        "Invalid test bundle SHA-256".to_owned(),
        format!("Expiry · Unavailable (a whole number of hours from 1 to {PERMIT_HOURS_MAX})"),
        "Current test's inputs · Unavailable (Not a test file)".to_owned(),
    ];
    let painted = |v: &mut VisualTestContext, text: &str| {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        v.debug_bounds(selector).is_some()
    };
    for text in &korean {
        assert!(painted(&mut v, text), "{text}");
    }
    v.update(|_, cx| {
        let look = d.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    redraw(&mut v);
    for text in &english {
        assert!(painted(&mut v, text), "{text}");
    }
    for text in &korean {
        assert!(!painted(&mut v, text), "{text}");
    }
    assert!(peer.next_call().is_none());
}
