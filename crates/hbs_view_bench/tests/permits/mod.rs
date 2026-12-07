//! Package UXR-W3I (ACC-7.43, `ux.md` 2.3 「무인 실행 허가의 목록」): the permit list dialog over
//! a station driven by hand (`BenchBarrier`), windowless.
use super::*;
use gpui::{TestAppContext, VisualTestContext};
use hbs_station::{
    BenchObservation, BenchPhase, ErrorData, ErrorObject, ErrorReason, IssuedPermit, PermitDevice,
    PermitReport,
    fixtures::{BenchBarrier, BenchCall, attach_bench},
};

fn permit(id: &str, expires_utc: i64, expired: Option<bool>) -> ListedPermit {
    ListedPermit {
        permit: id.into(),
        bench: "example_bench".into(),
        profile: "example_profile".into(),
        devices: vec![
            PermitDevice {
                device: "supply".into(),
                identity: Known::Known(DeviceIdentity::Matched),
            },
            PermitDevice {
                device: "scope".into(),
                identity: Known::Known(DeviceIdentity::Mismatched),
            },
        ],
        expires_utc,
        expired,
        test_bundle: None,
        without_watchdog: false,
    }
}

/// The two permits of `hbs_cli`'s `permits::tests` (2033-05-18 03:33:20 UTC and a second before
/// 1970), as the engine's answer gives them.
fn two(expired: [Option<bool>; 2]) -> Vec<ListedPermit> {
    let mut second = permit("second_permit", -1, expired[1]);
    second.bench = "other_bench".into();
    second.profile = "board_b".into();
    second.devices = vec![PermitDevice {
        device: "relay".into(),
        identity: Known::Known(DeviceIdentity::Undeclared),
    }];
    second.test_bundle = Some(format!("sha256:{}", "d".repeat(64)));
    second.without_watchdog = true;
    vec![permit("example_permit", 2_000_000_000, expired[0]), second]
}

/// The row of a permit is the line `hbs permit list` writes for it, word for word, in each
/// language (the hand lines are `hbs_cli`'s `the_permits_are_listed_for_a_person_in_the_chosen_
/// language`); an expiry state the engine did not give is `알 수 없음`, and an identity of a later
/// version is `이 버전이 모르는 값` with its spelling. Catches a word of the screen that drifts from
/// the command line's, an expiry state invented without the engine's moment, and an unknown
/// identity dropped.
#[test]
fn a_permits_row_is_the_line_of_hbs_permit_list() {
    let bundle = format!("sha256:{}", "d".repeat(64));
    let [first, second] = two([Some(false), Some(true)]).try_into().unwrap();
    assert_eq!(
        permit_line_in(UiLanguage::English, &first),
        "example_permit · Expires 2033-05-18 03:33:20 UTC · Before expiry time · Bench example_bench · DUT profile example_profile · Devices supply (Match), scope (Mismatch) · No test bundle"
    );
    assert_eq!(
        permit_line_in(UiLanguage::Korean, &second),
        format!(
            "second_permit · 만료 1969-12-31 23:59:59 UTC · 만료 시각 지남 · 벤치 other_bench · DUT 프로필 board_b · 장비 relay(선언 없음) · 테스트 묶음 {bundle} · 워치독 없는 무인 실행 허용"
        )
    );
    let mut unknown = permit("example_permit", 2_000_000_000, None);
    unknown.devices[1].identity = Known::Unrecognized("later".into());
    unknown.devices.truncate(2);
    assert_eq!(
        permit_line_in(UiLanguage::Korean, &unknown),
        "example_permit · 만료 2033-05-18 03:33:20 UTC · 알 수 없음 · 벤치 example_bench · DUT 프로필 example_profile · 장비 supply(일치), scope(이 버전이 모르는 값 later) · 테스트 묶음 없음"
    );
}

fn refusal(
    detail: &str,
    english: &str,
    korean: &str,
    kind: hbs_station::ControlErrorKind,
) -> ClientError {
    ClientError::Remote(ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some(detail.into()),
            reason: Some(Box::new(ErrorReason {
                english: english.into(),
                korean: korean.into(),
            })),
        },
    })
}

/// What a dialog case drives: the station, its hand port, the dialog, its window and the
/// events the dialog sent.
type Opened = (
    Entity<Station>,
    BenchBarrier,
    Entity<PermitListDialog>,
    VisualTestContext,
    Rc<RefCell<Vec<PermitListEvent>>>,
);

fn open(cx: &mut TestAppContext) -> Opened {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    let events: Rc<RefCell<Vec<PermitListEvent>>> = Rc::default();
    let seen = events.clone();
    let model = station.clone();
    let window = cx.open_window(gpui::size(gpui::px(1000.), gpui::px(700.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
        PermitListDialog::new(model, look, cx)
    });
    let dialog = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.update(|_, cx| {
        cx.subscribe(&dialog, move |_, e: &PermitListEvent, _| {
            seen.borrow_mut().push(e.clone())
        })
        .detach()
    });
    (station, port, dialog, visual, events)
}

/// The dialog shows the station's listing and sends nothing itself: before a read the header
/// says no count (`알 수 없음`), not an empty list; while the read waits it says
/// `요청됨 · 엔진 응답 대기`; the answer's two permits are the rows with the count and the read
/// time. [Revoke] asks for the confirmation with the row's id and line and sends no request.
/// While a revoke waits its row stays with `요청됨 · 엔진 응답 대기` and every [Revoke] and
/// [Refresh] is off with the reason; the answer's list replaces the rows. An empty answer says
/// `이 PC에 무인 실행 허가 없음`. Catches a revoke sent from the list without the confirmation, a
/// row dropped on sending, an empty list before the engine read, and a second request beside a
/// waiting one.
#[gpui::test]
fn the_list_shows_the_engines_read_and_a_revoke_asks_first(cx: &mut TestAppContext) {
    let (station, port, dialog, mut visual, events) = open(cx);
    let header =
        |visual: &mut VisualTestContext| visual.update(|_, cx| dialog.read(cx).header().to_owned());
    assert_eq!(header(&mut visual), "이 PC의 무인 실행 허가 · 알 수 없음");
    assert!(!visual.update(|_, cx| dialog.read(cx).says_none()));
    station
        .update(&mut visual, |s, cx| {
            s.request_permits(PermitRequest::List, cx)
        })
        .unwrap();
    visual.run_until_parked();
    assert_eq!(
        header(&mut visual),
        "이 PC의 무인 실행 허가 · 요청됨 · 엔진 응답 대기"
    );
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the list")
    };
    reply
        .send(Ok(PermitReport {
            listed_utc: Some(2_000_000_000),
            permits: two([Some(true), Some(true)]),
            revoked: None,
        }))
        .unwrap();
    visual.run_until_parked();
    assert_eq!(
        header(&mut visual),
        "이 PC의 무인 실행 허가 · 2개 · 2033-05-18 03:33:20 UTC에 읽음"
    );
    let rows = visual.update(|_, cx| dialog.read(cx).row_lines());
    assert_eq!(rows.len(), 2);
    assert!(
        rows[0].starts_with("example_permit · 만료 2033-05-18 03:33:20 UTC · 만료 시각 지남 · "),
        "{rows:?}"
    );
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    dialog.update(&mut visual, |d, cx| d.press_revoke(0, cx));
    visual.run_until_parked();
    let asked = events.borrow().clone();
    let [PermitListEvent::Revoke { id, line }] = asked.as_slice() else {
        panic!("expected the revoke's confirmation: {asked:?}")
    };
    assert_eq!(id.as_ref(), "example_permit");
    assert_eq!(line.korean, rows[0]);
    assert!(line.english.starts_with("example_permit · Expires "));
    assert!(port.next_call().is_none(), "the list sends nothing itself");

    station
        .update(&mut visual, |s, cx| {
            s.request_permits(PermitRequest::Revoke(Arc::from("example_permit")), cx)
        })
        .unwrap();
    visual.run_until_parked();
    let waiting = visual.update(|_, cx| dialog.read(cx).row_lines());
    assert_eq!(waiting.len(), 2, "the row stays until the answer");
    assert_eq!(waiting[0], format!("{} · 요청됨 · 엔진 응답 대기", rows[0]));
    assert_eq!(waiting[1], rows[1]);
    for index in [0, 1] {
        assert_eq!(
            visual.update(|_, cx| dialog.read(cx).revoke_reason(index)),
            Some("쓸 수 없음(엔진 응답 대기)".to_owned())
        );
    }
    events.borrow_mut().clear();
    dialog.update(&mut visual, |d, cx| {
        d.press_revoke(1, cx);
        d.press_refresh(cx);
    });
    assert!(events.borrow().is_empty());
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the revoke")
    };
    reply
        .send(Ok(PermitReport {
            listed_utc: Some(2_000_000_001),
            permits: two([Some(true), Some(true)])[1..].to_vec(),
            revoked: Some("example_permit".into()),
        }))
        .unwrap();
    visual.run_until_parked();
    assert_eq!(
        visual.update(|_, cx| dialog.read(cx).row_lines()),
        [rows[1].clone()]
    );
    assert_eq!(
        visual.update(|_, cx| dialog.read(cx).revoke_reason(0)),
        None
    );
    dialog.update(&mut visual, |d, cx| d.press_refresh(cx));
    assert_eq!(events.borrow().as_slice(), [PermitListEvent::Refresh]);

    station
        .update(&mut visual, |s, cx| {
            s.request_permits(PermitRequest::List, cx)
        })
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the list")
    };
    reply
        .send(Ok(PermitReport {
            listed_utc: None,
            permits: vec![],
            revoked: None,
        }))
        .unwrap();
    visual.run_until_parked();
    assert_eq!(
        header(&mut visual),
        "이 PC의 무인 실행 허가 · 0개 · 시각 알 수 없음"
    );
    assert!(visual.update(|_, cx| dialog.read(cx).says_none()));
}

/// The failure lines: an id the engine does not hold shows the engine's reason with the id; a
/// store it could not read is `쓸 수 없음(PC 저장소: <이유>)`; the listing stays. Catches a refusal
/// shown as revoked or hidden, and a store fault shown as no permit.
#[gpui::test]
fn a_refusal_and_a_store_fault_are_said_with_their_reason(cx: &mut TestAppContext) {
    let (station, port, dialog, mut visual, _) = open(cx);
    let failure = |visual: &mut VisualTestContext| {
        visual.update(|_, cx| dialog.read(cx).failure().map(str::to_owned))
    };
    station
        .update(&mut visual, |s, cx| {
            s.request_permits(PermitRequest::Revoke(Arc::from("gone_permit")), cx)
        })
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the revoke")
    };
    reply
        .send(Err(refusal(
            PERMIT_UNKNOWN,
            "Permit gone_permit not found",
            "허가 gone_permit 없음",
            hbs_station::ControlErrorKind::InvalidRequest,
        )))
        .unwrap();
    visual.run_until_parked();
    let said = failure(&mut visual).unwrap();
    assert!(
        said.starts_with("gone_permit · 거두기 · 코드 106 · "),
        "{said}"
    );
    assert!(said.ends_with("이유 · 허가 gone_permit 없음"), "{said}");
    station
        .update(&mut visual, |s, cx| {
            s.request_permits(PermitRequest::List, cx)
        })
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the list")
    };
    reply
        .send(Err(refusal(
            "store_format",
            "C:\\EXAMPLE\\machine\\permits.json · EXAMPLE",
            "C:\\EXAMPLE\\machine\\permits.json · 예시",
            hbs_station::ControlErrorKind::InvalidRequest,
        )))
        .unwrap();
    visual.run_until_parked();
    assert_eq!(
        failure(&mut visual).as_deref(),
        Some("쓸 수 없음(PC 저장소: C:\\EXAMPLE\\machine\\permits.json · 예시)")
    );
    assert_eq!(
        visual.update(|_, cx| dialog.read(cx).header().to_owned()),
        "이 PC의 무인 실행 허가 · 알 수 없음"
    );
}

/// Package UXR-T2 (review UXR-W3I F1): a read that could not be asked for is a line of the list
/// with its reason in the window's language, drawn, beside the header's `알 수 없음`; one that waits
/// for the engine session is said in the header. The next listing ends either, also one that says
/// the same as the last. Catches a reason kept from the screen, an unread list shown as empty, a
/// reason that does not follow the language, and one that outlives the read that came.
#[gpui::test]
fn a_read_that_could_not_be_asked_for_says_why(cx: &mut TestAppContext) {
    let (station, port, dialog, mut visual, _) = open(cx);
    let shown = |visual: &mut VisualTestContext| {
        visual.update(|_, cx| {
            let list = dialog.read(cx);
            (
                list.header().to_owned(),
                list.unread().map(str::to_owned),
                list.says_none(),
            )
        })
    };
    let tell = |visual: &mut VisualTestContext, read: PermitRead| {
        dialog.update(visual, |d, cx| d.set_read(read, cx));
        visual.run_until_parked();
    };
    let why = || {
        PermitRead::Unavailable(LocalizedText {
            english: "example reason".into(),
            korean: "예시 이유".into(),
        })
    };
    tell(&mut visual, why());
    let words = "쓸 수 없음(예시 이유)".to_owned();
    assert_eq!(
        shown(&mut visual),
        (
            "이 PC의 무인 실행 허가 · 알 수 없음".to_owned(),
            Some(words.clone()),
            false
        )
    );
    visual.update(|w, cx| w.draw(cx).clear(cx));
    let drawn: &'static str = Box::leak(hbs_ui::text_selector(&words).into_boxed_str());
    assert!(visual.debug_bounds(drawn).is_some(), "{drawn}");
    visual.update(|_, cx| {
        let look = dialog.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(UiLanguage::English, cx));
    });
    visual.run_until_parked();
    assert_eq!(
        shown(&mut visual).1.as_deref(),
        Some("Unavailable (example reason)")
    );
    visual.update(|_, cx| {
        let look = dialog.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
    });
    tell(&mut visual, PermitRead::OpeningSession);
    assert_eq!(
        shown(&mut visual),
        (
            "이 PC의 무인 실행 허가 · 세션 시작 중".to_owned(),
            None,
            false
        )
    );

    for read in [PermitRead::OpeningSession, why()] {
        tell(&mut visual, read);
        station
            .update(&mut visual, |s, cx| {
                s.request_permits(PermitRequest::List, cx)
            })
            .unwrap();
        let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
            panic!("expected the list")
        };
        reply
            .send(Ok(PermitReport {
                listed_utc: None,
                permits: vec![],
                revoked: None,
            }))
            .unwrap();
        visual.run_until_parked();
        assert_eq!(
            shown(&mut visual),
            (
                "이 PC의 무인 실행 허가 · 0개 · 시각 알 수 없음".to_owned(),
                None,
                true
            )
        );
    }
}

/// The bench panel's line of a permit issued in this app run says ` · 거둠` once the engine
/// answered it revoked, and stays (it is the fact of the issue). Catches the line dropped on a
/// revoke, or a permit said revoked before the engine's answer.
#[gpui::test]
fn the_panels_issued_permit_says_it_was_revoked(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let model = station.clone();
    let window = cx.open_window(gpui::size(gpui::px(1000.), gpui::px(700.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
        crate::BenchPanel::new(model, None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let mut snapshot = (*station.read_with(&visual, |s, _| s.snapshot())).clone();
    snapshot.bench.connection = Some(7);
    snapshot.bench.observation = Some(Arc::new(BenchObservation {
        idle_time: None,
        session: 7,
        revision: Some(1),
        closed: false,
        state: Known::Known(BenchPhase::Armed),
        fingerprint: Some("c".repeat(64)),
        permit: None,
        evidence: vec![],
        detail: None,
        devices: vec![],
        channels: vec![],
    }));
    snapshot.bench.permits = Arc::from([IssuedPermit {
        id: "example_permit".into(),
        session: 7,
        expires_utc: 2_000_000_000,
        test_bundle: None,
        without_watchdog: false,
    }]);
    let issued = |visual: &mut VisualTestContext| {
        visual.update(|_, cx| {
            panel
                .read(cx)
                .permits
                .iter()
                .map(|l| l.to_string())
                .collect::<Vec<_>>()
        })
    };
    station.update(&mut visual, |s, cx| {
        hbs_station::fixtures::publish(s, snapshot.clone(), cx)
    });
    visual.run_until_parked();
    let before = issued(&mut visual);
    assert_eq!(before.len(), 1);
    assert!(!before[0].ends_with(" · 거둠"), "{before:?}");
    snapshot.bench.pc_permits.revoked = Arc::from([Arc::from("example_permit")]);
    station.update(&mut visual, |s, cx| {
        hbs_station::fixtures::publish(s, snapshot, cx)
    });
    visual.run_until_parked();
    assert_eq!(issued(&mut visual), [format!("{} · 거둠", before[0])]);
}
