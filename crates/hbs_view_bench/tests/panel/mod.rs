//! Windowless GPUI paint and document editing through the same services as the bench page.
use super::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use hbs_station::{BenchChannel, BenchDevice, ChannelOutcome, DeviceIdentity, DevicePhase, Known};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};

#[gpui::test]
fn ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible(
    cx: &mut TestAppContext,
) {
    let folder = hbs_testkit::scratch_dir("bench-ledger");
    let path = folder.join("energize.json");
    std::fs::write(
        &path,
        include_bytes!("../../../../fixtures/s3/store/energize.json"),
    )
    .unwrap();
    let root = hbs_workspace::StoreRoot::new(folder).unwrap();
    let station = cx.new(|cx| Station::new(None, cx));
    let (panel, visual) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station, Some(Ok(root)), look, 0, cx)
    });
    visual.run_until_parked();
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        let panel = panel.read(cx);
        let frame = panel.frame(cx);
        assert_eq!(frame.rows.len(), 1);
        assert_eq!(frame.rows[0].label.as_deref(), Some("통전 가능성 남음"));
        assert_eq!(
            frame.rows[0].detail.as_deref(),
            Some("벤치 example_bench · 장비 supply · 끝점 output · 채널 1 · 역할 main")
        );
        assert_eq!(
            panel.ledger_line(hbs_ui::UiLanguage::Korean),
            "통전 기록부 · 마지막 조회 1채널"
        );
    });
    std::fs::write(&path, b"{").unwrap();
    visual.update(|_, cx| panel.update(cx, |p, cx| p.read_ledger(cx)));
    visual.run_until_parked();
    // FX-SAFE3 fix F1: the store's own words for the broken file, read here beside the panel.
    let store = hbs_workspace::StoreRoot::new(path.parent().unwrap().to_path_buf()).unwrap();
    let read = hbs_workspace::energize_channels(&store)
        .unwrap_err()
        .message_in(hbs_workspace::Language::Korean);
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        let p = panel.read(cx);
        assert!(p.frame(cx).rows.is_empty());
        assert!(
            p.ledger_line(hbs_ui::UiLanguage::Korean)
                .starts_with("통전 기록부 · 쓸 수 없음(")
        );
        // Without a connection, `안전 상태로` says the station's one judgment: the ledger that
        // could not be read, not `연결 안 됨`.
        assert_eq!(
            p.safe_label.as_ref(),
            format!("안전 상태로 · 쓸 수 없음(통전 기록부를 읽지 못함: {read})")
        );
    });
}

#[gpui::test]
fn rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority(
    cx: &mut TestAppContext,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let mut snap = BenchSnapshot::default();
    snap.connection = Some(7);
    snap.observation = Some(Arc::new(BenchObservation {
        idle_time: None,
        session: 7,
        revision: Some(3),
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: Some("c".repeat(64)),
        permit: None,
        evidence: vec![],
        detail: None,
        devices: vec![BenchDevice {
            connection: "bus".into(),
            device: "relay".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Matched),
            unreadable_protection: Some(false),
            unverified_safety: Some(true),
            evidence: vec![
                hbs_station::BenchEvidence {
                    unavailable: None,
                    kind: Known::Known(hbs_station::EvidenceKind::ChannelFact),
                    source: Known::Known(hbs_station::EvidenceSource::BenchDriver),
                    subject: hbs_station::EvidenceSubject {
                        endpoint: Some("bank".into()),
                        channel: Some("1".into()),
                        ..Default::default()
                    },
                    origin: Some(Known::Known(hbs_schema::Origin::Acknowledged)),
                    clock: Some(Known::Known(hbs_schema::ClockName::Engine)),
                    requested: None,
                    observed: None,
                    detail: None,
                },
                hbs_station::BenchEvidence {
                    unavailable: None,
                    kind: Known::Known(hbs_station::EvidenceKind::Verification),
                    source: Known::Known(hbs_station::EvidenceSource::Engine),
                    subject: hbs_station::EvidenceSubject {
                        name: Some("base".into()),
                        ..Default::default()
                    },
                    origin: None,
                    clock: None,
                    requested: None,
                    observed: Some(hbs_station::EvidenceValue::Text("self_simulated".into())),
                    detail: None,
                },
            ],
        }],
        channels: vec![
            BenchChannel {
                device: "relay".into(),
                endpoint: "bank".into(),
                channel: "1".into(),
                role: Some("main".into()),
                outcome: Some(Known::Known(ChannelOutcome::Confirmed)),
                detail: None,
            },
            BenchChannel {
                device: "relay".into(),
                endpoint: "bank".into(),
                channel: "2".into(),
                role: None,
                outcome: None,
                detail: None,
            },
        ],
    }));
    visual.update(|_, cx| panel.update(cx, |p, cx| p.refresh(&snap, cx)));
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.draw(cx).clear(cx);
        let p = panel.read(cx);
        let frame = p.frame(cx);
        assert_eq!(
            frame
                .rows
                .iter()
                .map(|r| (r.depth, r.label.as_deref().unwrap()))
                .collect::<Vec<_>>(),
            [(0, "bus"), (1, "relay"), (2, "bank · 1"), (2, "bank · 2")]
        );
        let known = frame.rows[2].detail.as_deref().unwrap();
        assert!(
            known.contains("main")
                && known.contains("벤치 드라이버")
                && known.contains("응답 확인")
                && known.contains("자기 시뮬레이션과 일치")
                && known.contains("나이 알 수 없음")
        );
        let unwired = frame.rows[3].detail.as_deref().unwrap();
        assert!(
            unwired.contains("배선 없음") && unwired.contains("원천 알 수 없음 · 출처 알 수 없음")
        );
        let enabled = |action| {
            p.enabled[BenchAction::items(hbs_ui::UiLanguage::Korean)
                .iter()
                .position(|(a, _, _)| *a == action)
                .unwrap()]
        };
        assert!(
            enabled(BenchAction::Arm)
                && enabled(BenchAction::MakeSafe)
                && !enabled(BenchAction::Keep)
                && !enabled(BenchAction::IssuePermit)
        );
    });
    snap.pending = Some(hbs_station::BenchOperation::MakeSafe);
    visual.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.refresh(&snap, cx);
            assert!(
                p.status.contains("무장 안 됨")
                    && p.status.contains("안전 상태로 · 요청됨 · 엔진 응답 대기")
            );
            assert!(!BenchAction::MakeSafe.enabled(&snap));
        })
    });
    snap.pending = None;
    snap.stale = true;
    visual.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.refresh(&snap, cx);
            assert_eq!(p.status.as_ref(), "무장 안 됨 · 낡음");
            assert!(!BenchAction::Arm.enabled(&snap) && BenchAction::MakeSafe.enabled(&snap));
        })
    });
}

#[gpui::test]
fn bench_editor_changes_one_declared_value_and_only_save_changes_disk(cx: &mut TestAppContext) {
    use std::{fs, path::Path};
    let root = hbs_testkit::scratch_dir("bench-editor");
    let pack = root.join("product/demo");
    fs::create_dir_all(pack.join("types")).unwrap();
    fs::create_dir_all(pack.join("commands")).unwrap();
    const DEMO: &str =
        include_str!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml");
    fs::write(
        pack.join("pack.toml"),
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml"),
    )
    .unwrap();
    fs::write(
        pack.join("types/fan.type.toml"),
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"),
    )
    .unwrap();
    fs::write(
        pack.join("commands/fan.hbt"),
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt"),
    )
    .unwrap();
    fs::write(
        pack.join("fan.driver.toml"),
        format!("settings = {{ gain = {{ type = 'int', range = '1 .. 9' }} }}\n{DEMO}"),
    )
    .unwrap();
    let bench = root.join("settings.bench.toml");
    let original = include_str!("../../../../fixtures/s4/bench/settings.bench.toml")
        .replace("example.probe", "demo.fan_ascii");
    fs::write(&bench, &original).unwrap();
    let docs = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let regs = cx.new(|cx| {
        Registries::new(
            PackPlaceInputs::new(Arc::<Path>::from(root.join("product"))),
            project.clone(),
            docs.clone(),
            cx,
        )
    });
    docs.update(cx, |d, cx| d.open(&bench, cx)).unwrap();
    let station = cx.new(|cx| Station::new(None, cx));
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let window = cx.open_window(size(px(780.), px(520.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchEditor::new(
            BenchEditorServices {
                documents: docs.clone(),
                registries: regs.clone(),
                station: station.clone(),
            },
            id,
            look,
            0,
            window,
            cx,
        )
    });
    let editor = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = editor.read(cx).frame(cx);
        assert!(
            frame
                .rows
                .iter()
                .any(|r| r.label.as_deref() == Some("sensor · gain")
                    && r.detail.as_deref().is_some_and(|s| s.contains("1 .. 9"))),
            "{frame:?}"
        );
        assert!(
            frame
                .rows
                .iter()
                .any(|r| r.label.as_deref() == Some("sensor · extra")
                    && r.detail.as_deref().is_some_and(|s| s.contains("'원문'")))
        );
        assert!(
            frame
                .rows
                .iter()
                .any(|row| row.label.as_deref() == Some("sensor · 드라이버")
                    && row
                        .detail
                        .as_deref()
                        .is_some_and(|text| text.contains("demo.fan_ascii")
                            && text.contains("제품 자리(미검증)")))
        );
        editor.update(cx, |e, cx| {
            e.select(0, w, cx);
            e.apply("7".into(), cx)
        });
    });
    visual.run_until_parked();
    let expected = original.replace("gain = 2", "gain = 7");
    visual.update(|_, cx| {
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            expected.as_bytes()
        );
        assert_eq!(fs::read(&bench).unwrap(), original.as_bytes());
        docs.update(cx, |d, cx| d.undo(id, cx)).unwrap();
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            original.as_bytes()
        );
        docs.update(cx, |d, cx| d.redo(id, cx)).unwrap();
        docs.update(cx, |d, cx| d.save(id, cx)).unwrap();
    });
    visual.run_until_parked();
    assert_eq!(fs::read(&bench).unwrap(), expected.as_bytes());
    #[cfg(feature = "fixtures")]
    {
        visual.update(|w, cx| {
            let mut snapshot = (*station.read(cx).snapshot()).clone();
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
            station.update(cx, |s, cx| hbs_station::fixtures::publish(s, snapshot, cx));
            editor.update(cx, |e, cx| {
                e.select(0, w, cx);
                e.apply("8".into(), cx);
            });
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(
                docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
                expected.as_bytes()
            );
        });
        assert_eq!(fs::read(&bench).unwrap(), expected.as_bytes());
    }
}

#[gpui::test]
fn idle_countdown_uses_the_reported_clock_sample_and_never_declares_a_safe_state(
    cx: &mut gpui::TestAppContext,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let win = cx.open_window(gpui::size(gpui::px(700.), gpui::px(460.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = win.root(cx).unwrap();
    let start = std::time::Instant::now();
    panel.update(cx, |v, cx| {
        v.clock = Some((
            start,
            hbs_station::BenchIdleTime {
                observed_ns: 3_500_000_000,
                deadline_ns: 10_000_000_000,
            },
        ));
        v.refresh_clock(start + std::time::Duration::from_millis(2010), cx);
        assert_eq!(
            v.countdown
                .map(|c| c.text_in(hbs_ui::UiLanguage::Korean))
                .as_deref(),
            Some("유휴 한계까지 약 5초 · 엔진 시계 기준")
        );
        assert!(v.tick.is_some());
        v.refresh_clock(start + std::time::Duration::from_secs(7), cx);
        assert_eq!(
            v.countdown
                .map(|c| c.text_in(hbs_ui::UiLanguage::Korean))
                .as_deref(),
            Some("유휴 한계 도달 · 엔진 관찰 대기")
        );
        assert!(v.tick.is_none());
        v.clock = None;
        v.refresh_clock(start, cx);
        assert!(v.countdown.is_none() && v.tick.is_none());
    });
}

fn observed(state: BenchPhase) -> BenchSnapshot {
    let mut snap = BenchSnapshot::default();
    snap.connection = Some(7);
    snap.observation = Some(Arc::new(BenchObservation {
        idle_time: None,
        session: 7,
        revision: Some(1),
        closed: false,
        state: Known::Known(state),
        fingerprint: Some("c".repeat(64)),
        permit: None,
        evidence: vec![],
        detail: None,
        devices: vec![],
        channels: vec![],
    }));
    snap
}

#[gpui::test]
fn an_issued_permit_shows_its_id_expiry_and_the_command_line_that_takes_it(
    cx: &mut TestAppContext,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let mut snap = observed(BenchPhase::Armed);
    snap.permits = Arc::from([hbs_station::IssuedPermit {
        id: "permit_EXAMPLE0001".into(),
        session: 7,
        expires_utc: 1_764_086_400,
        test_bundle: None,
        without_watchdog: true,
    }]);
    visual.update(|_, cx| panel.update(cx, |p, cx| p.refresh(&snap, cx)));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        visual
            .debug_bounds(
                "text:무인 실행 허가 · permit_EXAMPLE0001 · 만료 2025-11-25 16:00:00 UTC · 테스트 묶음 없음 · 명령줄: hbs run … --arm permit_EXAMPLE0001 · 워치독 없는 무인 실행 허용"
            )
            .is_some()
    );
}

/// FR-UXB-10: the state lines of the panel (the bench state, the idle countdown, the fault and
/// the energization ledger) are drawn with an icon beside their words, the icon following the
/// state. Catches words drawn alone, and one icon for a confirmed safe bench and an
/// unconfirmed one.
#[gpui::test]
fn the_panel_state_lines_have_the_icon_of_their_state(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let mut faulted = observed(BenchPhase::Disarmed);
    faulted.error = Some(Arc::new(hbs_station::BenchFault::ReplySession {
        expected: Some(7),
        reported: 8,
    }));
    for (snap, lines) in [
        (
            observed(BenchPhase::Armed),
            vec![
                "status:triangle-alert.svg:무장됨",
                "status:triangle-alert.svg:유휴 한계 · 남은 시간 알 수 없음",
            ],
        ),
        (
            observed(BenchPhase::SafeConfirmed),
            vec!["status:circle-check.svg:안전(확인됨)"],
        ),
        (
            observed(BenchPhase::SafeUnconfirmed),
            vec!["status:circle-x.svg:안전 미확인"],
        ),
        (
            observed(BenchPhase::Disarmed),
            vec!["status:info.svg:무장 안 됨"],
        ),
        (faulted, vec!["status:circle-x.svg:무장 안 됨"]),
    ] {
        visual.update(|_, cx| panel.update(cx, |p, cx| p.refresh(&snap, cx)));
        visual.run_until_parked();
        visual.update(|w, cx| w.draw(cx).clear(cx));
        for line in lines {
            let selector: &'static str = Box::leak(line.to_owned().into_boxed_str());
            assert!(visual.debug_bounds(selector).is_some(), "{line}");
        }
    }
    // The fault line itself is an error, and the ledger without a store is a warning.
    let detail = visual.update(|_, cx| panel.read(cx).detail.clone().unwrap());
    let selector: &'static str =
        Box::leak(format!("status:circle-x.svg:{detail}").into_boxed_str());
    assert!(visual.debug_bounds(selector).is_some(), "{detail}");
    assert!(
        visual
            .debug_bounds("status:triangle-alert.svg:통전 기록부 · 쓸 수 없음(저장소 위치 없음)")
            .is_some()
    );

    visual.simulate_resize(size(px(220.), px(350.)));
    visual.update(|w, cx| w.draw(cx).clear(cx));
    let words = visual
        .debug_bounds("text:쓸 수 없음(저장소 위치 없음)")
        .unwrap();
    assert!(words.size.width > px(0.) && words.right() <= px(220.));
    visual.simulate_mouse_move(words.center(), None, gpui::Modifiers::none());
    visual
        .executor()
        .advance_clock(std::time::Duration::from_millis(600));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    assert!(visual.debug_bounds("tooltip").is_some());
}

/// BB3-UI F1 (`ux.md` 4, J57): the panel taller than its region (a low dock) scrolls with the
/// kit's vertical bar over the panel; a region that holds it shows none. Catches the panel that
/// scrolled without a bar before. BB3-UI F9: the ledger line's status selector says the words
/// the panel paints (`통전 기록부 · <value>`) without a field kept for it.
#[gpui::test]
fn a_panel_taller_than_its_region_shows_the_kit_bar(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    assert!(visual.update(|_, cx| panel.read(cx).bar.frame()).is_none());
    assert!(
        visual
            .debug_bounds("status:triangle-alert.svg:통전 기록부 · 쓸 수 없음(저장소 위치 없음)")
            .is_some()
    );
    visual.simulate_resize(size(px(320.), px(120.)));
    visual.update(|w, cx| w.draw(cx).clear(cx));
    let frame = visual
        .update(|_, cx| panel.read(cx).bar.frame())
        .expect("a low dock scrolls the panel with a bar");
    let shown = visual.debug_bounds("bench-panel").unwrap();
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.top() >= shown.top() && frame.track.bottom() <= shown.bottom(),
        "{frame:?} outside {shown:?}"
    );
}

fn discovered() -> (hbs_station::DiscoveryQuery, hbs_station::DiscoveryCandidate) {
    (
        hbs_station::DiscoveryQuery {
            driver: "demo.fan_ascii".into(),
            transport: "serial".into(),
        },
        hbs_station::DiscoveryCandidate {
            address: "serial:usb=FFFF:0001:EXAMPLE0001".into(),
            hint: hbs_station::DiscoveryHint {
                serial: Some("EXAMPLE0001".into()),
                ..Default::default()
            },
        },
    )
}

/// FX-WIZ, FR-UXB-20: the panel's tree shows the last discovery under the driver and transport
/// it asked for, each address with the clue the system gave, and its buttons that cannot act say
/// why, as the palette does. Catches a discovery the panel does not show (its [Discover] used to
/// open the setup wizard), an address shown without its query, and an off button with no reason.
#[gpui::test]
fn the_panel_shows_a_discovery_under_its_query_and_says_why_a_button_is_off(
    cx: &mut TestAppContext,
) {
    let station = cx.new(|cx| Station::new(None, cx));
    let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(station.clone(), None, look, 0, cx)
    });
    let panel = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let (query, candidate) = discovered();
    let mut snap = BenchSnapshot::default();
    snap.discovery = Some(query);
    snap.candidates = Some(Arc::from([candidate]));
    visual.update(|_, cx| panel.update(cx, |p, cx| p.refresh(&snap, cx)));
    visual.run_until_parked();
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = panel.read(cx).frame(cx);
        let rows: Vec<_> = frame
            .rows
            .iter()
            .map(|r| {
                (
                    r.depth,
                    r.label.as_deref().unwrap().to_owned(),
                    r.detail.as_deref().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (
                    0,
                    "탐색 · demo.fan_ascii · serial".to_owned(),
                    "탐색된 주소 1개".to_owned()
                ),
                (
                    1,
                    "serial:usb=FFFF:0001:EXAMPLE0001".to_owned(),
                    "탐색 단서 · 제조사 알 수 없음 · 모델 알 수 없음 · 시리얼 EXAMPLE0001 · 위치 알 수 없음 · USB 시리얼 주소 · 실장비 미검증".to_owned()
                )
            ]
        );
    });
    // Disconnected: arming says why; connected: discovery, preflight and connection say why.
    assert!(
        visual
            .debug_bounds("bench-arm-unavailable:쓸 수 없음(연결 안 됨)")
            .is_some()
    );
    assert!(
        visual
            .debug_bounds("bench-connect-unavailable:쓸 수 없음(연결 안 됨)")
            .is_none()
    );
    snap.connection = Some(7);
    visual.update(|_, cx| panel.update(cx, |p, cx| p.refresh(&snap, cx)));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    assert!(visual.debug_bounds("text:사전 점검 시작").is_none());
    for id in ["bench-discover", "bench-connect"] {
        let selector: &'static str = Box::leak(
            format!("{id}-unavailable:쓸 수 없음(벤치가 연결되어 있음)").into_boxed_str(),
        );
        assert!(visual.debug_bounds(selector).is_some(), "{selector}");
    }
}

/// FX-WIZ, FR-UXA-46: the bench page has the panel's [Discover], [Identity check] and [Connect].
/// A press asks for the panel's own action for the page's document; a button that cannot act is
/// off for the panel's reason and asks nothing; the page shows each device's identity with the
/// stage it comes from and the last discovery. Catches a page without the actions, a press that
/// asks for another action or document, an off button that still asks, its reason differing from
/// the panel's, and a preflight's identity shown as if read from a device.
#[cfg(feature = "fixtures")]
#[gpui::test]
fn the_bench_page_asks_for_the_panels_actions_and_shows_identities_and_discovery(
    cx: &mut TestAppContext,
) {
    use std::fs;
    let root = hbs_testkit::scratch_dir("bench-page-actions");
    fs::create_dir(root.join("product")).unwrap();
    let bench = root.join("settings.bench.toml");
    fs::write(
        &bench,
        include_str!("../../../../fixtures/s4/bench/settings.bench.toml"),
    )
    .unwrap();
    let docs = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let regs = cx.new(|cx| {
        Registries::new(
            PackPlaceInputs::new(Arc::<std::path::Path>::from(root.join("product"))),
            project.clone(),
            docs.clone(),
            cx,
        )
    });
    docs.update(cx, |d, cx| d.open(&bench, cx)).unwrap();
    let station = cx.new(|cx| Station::new(None, cx));
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let window = cx.open_window(size(px(900.), px(600.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchEditor::new(
            BenchEditorServices {
                documents: docs.clone(),
                registries: regs.clone(),
                station: station.clone(),
            },
            id,
            look,
            0,
            window,
            cx,
        )
    });
    let editor = window.root(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = asked.clone();
    let _watch = visual.update(|_, cx| {
        cx.subscribe(&editor, move |_, request: &BenchPageAction, _| {
            sink.borrow_mut().push(*request)
        })
    });
    visual.run_until_parked();
    let press = |visual: &mut VisualTestContext, id: &str| {
        visual.update(|w, cx| w.draw(cx).clear(cx));
        let selector: &'static str = Box::leak(format!("{id}-label").into_boxed_str());
        let bounds = visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("missing {selector}"));
        visual.simulate_click(bounds.center(), gpui::Modifiers::none());
        visual.run_until_parked();
    };
    for id in [
        "bench-page-discover",
        "bench-page-identify",
        "bench-page-connect",
    ] {
        press(&mut visual, id);
    }
    assert_eq!(
        *asked.borrow(),
        [
            BenchAction::Discover,
            BenchAction::Preflight,
            BenchAction::Connect
        ]
        .map(|action| BenchPageAction {
            action,
            document: id
        })
    );
    // A preflight and a discovery: their rows on the page.
    let (query, candidate) = discovered();
    let preflight = Arc::new(BenchObservation {
        idle_time: None,
        session: 0,
        revision: None,
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: None,
        devices: vec![BenchDevice {
            device: "sensor".into(),
            connection: "sensor".into(),
            state: Known::Known(DevicePhase::Disconnected),
            identity: Known::Known(DeviceIdentity::Unverifiable),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![],
        }],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    });
    visual.update(|_, cx| {
        let mut snapshot = (*station.read(cx).snapshot()).clone();
        snapshot.bench.preflight = Some(preflight);
        snapshot.bench.discovery = Some(query);
        snapshot.bench.candidates = Some(Arc::from([candidate]));
        station.update(cx, |s, cx| hbs_station::fixtures::publish(s, snapshot, cx));
    });
    visual.run_until_parked();
    let rows = visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        editor
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|r| {
                (
                    r.label.as_deref().unwrap().to_owned(),
                    r.detail.as_deref().unwrap_or("").to_owned(),
                )
            })
            .collect::<Vec<_>>()
    });
    let tail = &rows[rows.len() - 3..];
    assert_eq!(
        tail,
        [
            (
                "sensor · 신원".to_owned(),
                "연결 안 됨 · 확인할 수 없음 · 사전 점검".to_owned()
            ),
            (
                "탐색 · demo.fan_ascii · serial".to_owned(),
                "탐색된 주소 1개".to_owned()
            ),
            (
                "serial:usb=FFFF:0001:EXAMPLE0001".to_owned(),
                "탐색 단서 · 제조사 알 수 없음 · 모델 알 수 없음 · 시리얼 EXAMPLE0001 · 위치 알 수 없음 · USB 시리얼 주소 · 실장비 미검증".to_owned()
            )
        ]
    );
    // Connected: the three are off for the panel's reason, and a press asks nothing.
    let snap = visual.update(|_, cx| {
        let mut snapshot = (*station.read(cx).snapshot()).clone();
        snapshot.bench.connection = Some(4);
        station.update(cx, |s, cx| {
            hbs_station::fixtures::publish(s, snapshot.clone(), cx)
        });
        snapshot.bench
    });
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    for (id, action) in [
        ("bench-page-discover", BenchAction::Discover),
        ("bench-page-identify", BenchAction::Preflight),
        ("bench-page-connect", BenchAction::Connect),
    ] {
        let why = action.unavailable(&snap).unwrap();
        let reason = why.text(hbs_ui::UiLanguage::Korean);
        assert_eq!(reason, "벤치가 연결되어 있음");
        let selector: &'static str =
            Box::leak(format!("{id}-unavailable:쓸 수 없음({reason})").into_boxed_str());
        assert!(visual.debug_bounds(selector).is_some(), "{selector}");
    }
    press(&mut visual, "bench-page-connect");
    assert_eq!(asked.borrow().len(), 3);
    assert_eq!(
        visual.update(|_, cx| editor.read(cx).message(cx).map(|m| m.to_string())),
        Some("쓸 수 없음(벤치가 연결되어 있음)".to_owned())
    );
}

mod bb_fg;
mod fx_safe;
mod lb_g;

#[gpui::test]
fn make_safe_keeps_its_reason_in_one_line_and_its_shortcut_visible_at_ui14(
    cx: &mut TestAppContext,
) {
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let station = cx.new(|cx| Station::new(None, cx));
        let window = cx.open_window(gpui::size(px(720.), px(640.)), |w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(14).unwrap();
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            BenchPanel::new(station, None, look, 0, cx)
        });
        let panel = window.root(cx).unwrap();
        let mut v = gpui::VisualTestContext::from_window(window.into(), cx);
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        let reason = v.update(|_, cx| panel.read(cx).safe_label.clone());
        let selector: &'static str = Box::leak(hbs_ui::text_selector(&reason).into_boxed_str());
        let single_line = v.debug_bounds(selector).unwrap().size.height;
        let narrow_width = px(220.);
        v.simulate_resize(gpui::size(narrow_width, px(640.)));
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        let safe = v
            .debug_bounds(lang.label("text:Make safe", "text:안전 상태로"))
            .unwrap();
        let tip = v.debug_bounds(selector).unwrap();
        assert!(safe.size.width > px(0.) && safe.bottom() <= tip.top());
        assert!(
            tip.right() <= narrow_width && tip.size.height == single_line,
            "{reason}: {tip:?} vs {single_line:?}"
        );
    }
}

#[gpui::test]
fn selected_file_shows_the_saved_wires_before_discovery_and_clears_them_when_it_changes(
    cx: &mut TestAppContext,
) {
    let folder = hbs_testkit::scratch_dir("bench-panel-declarations");
    let path = folder.join("desk3.bench.toml");
    std::fs::write(
        &path,
        include_bytes!("../../../../fixtures/s2/example/benches/desk3.bench.toml"),
    )
    .unwrap();
    let context = cx.new(hbs_workspace::WorkspaceContext::new);
    let docs = cx.new(Documents::new);
    let station = cx.new(|cx| Station::new(None, cx));
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
        let mut panel = BenchPanel::new(station, None, look, 0, cx);
        panel.bind_context(&context, &docs, cx);
        panel
    });
    context.update(w, |c, cx| {
        c.set(None, Some(path.as_path().into()), None, cx)
    });
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    let rows = w.update(|_, cx| panel.read(cx).frame(cx).rows);
    assert!(
        rows.iter().any(|r| {
            r.label.as_deref() == Some("psu1")
                && r.detail.as_deref() == Some("→ main (Unknown)")
                && r.icon == Some(Icon::Device)
        }),
        "{rows:?}"
    );
    let dut = folder.join("ecu_a.dut.toml");
    std::fs::write(
        &dut,
        include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.dut.toml"),
    )
    .unwrap();
    context.update(w, |c, cx| {
        c.set(
            Some(dut.as_path().into()),
            Some(path.as_path().into()),
            None,
            cx,
        )
    });
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    assert!(w.update(|_, cx| {
        panel.read(cx).frame(cx).rows.iter().any(|r| {
            r.label.as_deref() == Some("psu1") && r.detail.as_deref() == Some("→ main (supply)")
        })
    }));
    context.update(w, |c, cx| {
        c.set(
            None,
            Some(folder.join("missing.bench.toml").into()),
            None,
            cx,
        )
    });
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    let rows = w.update(|_, cx| panel.read(cx).frame(cx).rows);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].icon, Some(Icon::Warning));
}

/// Package FU3-UI (owner check 3, the mock's bench panel `padding: 10px 12px`, key column 84,
/// the device list outside the padding): at UI 14 and 18 the Bench section stands 12 DIP in
/// from the panel's side and 10 DIP below its top, its keys take 84 DIP, and the device list
/// with its rule runs from one edge of the panel to the other. Catches the 7 DIP padding, the
/// 78 DIP keys and the device list inside the padding of before.
#[gpui::test]
fn the_bench_panel_keeps_the_mocks_padding_and_its_device_list_runs_to_the_edges(
    cx: &mut TestAppContext,
) {
    for base in [14, 18] {
        let station = cx.new(|cx| Station::new(None, cx));
        let window = cx.open_window(gpui::size(px(400.), px(640.)), |w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(base).unwrap();
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx);
                a.set_language(hbs_ui::UiLanguage::English, cx);
            });
            BenchPanel::new(station, None, look, 0, cx)
        });
        let mut v = gpui::VisualTestContext::from_window(window.into(), cx);
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        // The kit's steps (package UXR-VIS): the section at the section margin so its words
        // stand on the start line, a gap step above it, the narrow key column.
        let step = |at_14: f32| (at_14 * base as f32 / 14.).round();
        let near = |a: gpui::Pixels, b: f32| (a - px(b)).abs() <= px(0.5);
        let panel = v.debug_bounds("bench-panel").unwrap();
        let summary = v.debug_bounds("bench-summary").unwrap();
        assert!(near(summary.left() - panel.left(), step(4.)), "{summary:?}");
        assert!(
            near(panel.right() - summary.right(), step(4.)),
            "{summary:?}"
        );
        assert!(near(summary.top() - panel.top(), step(8.)), "{summary:?}");
        let key = v.debug_bounds("text:Bench file").unwrap();
        assert!(near(key.left() - panel.left(), step(12.)), "{key:?}");
        // The section's (i) is the kit's one place: after the heading, centred on its line
        // (review L21).
        let info = v.debug_bounds("section-info").unwrap();
        let heading = v.debug_bounds("text:Bench").unwrap();
        assert!(info.left() > heading.right(), "{info:?} after {heading:?}");
        assert!(
            (info.center().y - heading.center().y).abs() <= px(1.),
            "{info:?}"
        );
        assert!(near(key.size.width, step(88.)), "{key:?}");
        let list = v.debug_bounds("bench-device-list").unwrap();
        assert!(near(list.left() - panel.left(), 0.) && near(panel.right() - list.right(), 0.));
    }
}
