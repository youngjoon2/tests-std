use super::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use hbs_station::{
    DiscoveryHint, Station,
    fixtures::{BenchBarrier, BenchCall, DiscoveryResult, attach_bench},
};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};
use std::fs;
#[gpui::test]
fn wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("bench-wizard");
    let registry_project = root.join("registry-project");
    let pack = registry_project.join(".hbstudio/packs/demo");
    fs::create_dir(root.join("product")).unwrap();
    let trust = root.join("machine");
    fs::create_dir(&trust).unwrap();
    fs::create_dir_all(pack.join("types")).unwrap();
    fs::create_dir_all(pack.join("commands")).unwrap();
    for (name, bytes) in [
        (
            "pack.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml")
                .as_slice(),
        ),
        (
            "fan.driver.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml")
                .as_slice(),
        ),
        (
            "types/fan.type.toml",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml")
                .as_slice(),
        ),
        (
            "commands/fan.hbt",
            include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt")
                .as_slice(),
        ),
    ] {
        fs::write(pack.join(name), bytes).unwrap();
    }
    fs::write(
        registry_project.join("hbstudio.toml"),
        include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml"),
    )
    .unwrap();
    let folder = root.join("workspace");
    fs::create_dir(&folder).unwrap();
    let docs = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(docs.clone(), ScanLimits::PRODUCT, cx));
    let regs = cx.new(|cx| {
        Registries::new(
            PackPlaceInputs::new(Arc::from(root.join("product")))
                .with_trust_root(hbs_workspace::StoreRoot::new(trust.clone())),
            project.clone(),
            docs.clone(),
            cx,
        )
    });
    project
        .update(cx, |p, cx| p.open_folder(&registry_project, cx))
        .unwrap();
    let station = cx.new(|cx| Station::new(None, cx));
    let peer = BenchBarrier::default();
    station.update(cx, |s, cx| attach_bench(s, 3, peer.clone(), cx));
    cx.run_until_parked();
    let services = BenchEditorServices {
        documents: docs.clone(),
        registries: regs.clone(),
        station: station.clone(),
    };
    let win = cx.open_window(size(px(720.), px(680.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchSetupWizard::new(services.clone(), Arc::from(folder.clone()), look, w, cx)
    });
    let wizard = win.root(cx).unwrap();
    let mut v = VisualTestContext::from_window(win.into(), cx);
    let cancelled = std::rc::Rc::new(std::cell::Cell::new(0));
    v.update(|w, cx| {
        let count = cancelled.clone();
        wizard.update(cx, |s, cx| {
            cx.subscribe(&wizard, move |_, _, e: &SetupWizardEvent, _| {
                if matches!(e, SetupWizardEvent::Cancel) {
                    count.set(count.get() + 1)
                }
            })
            .detach();
            if let Some(menu) = s.menus.iter().flatten().next() {
                menu.read(cx).focus_handle().focus(w, cx);
            }
        });
        w.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse("escape").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
    });
    v.run_until_parked();
    assert_eq!(cancelled.get(), 1);
    v.update(|w, cx| {
        wizard.update(cx, |s, cx| {
            s.choose(Choice::Type, "demo.fan@1", cx);
            let menu = s.menus[Choice::Driver as usize].clone().unwrap();
            menu.update(cx, |m, cx| m.toggle(w, cx));
            assert!(menu.read(cx).is_open());
            assert_eq!(menu.read(cx).active_index(), None);
            s.choose(Choice::Driver, "demo.fan_ascii", cx);
            assert!(s.selection.driver.is_none());
        })
    });
    fs::write(
        trust.join("trust.json"),
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    )
    .unwrap();
    v.update(|_, cx| regs.update(cx, |r, cx| r.reload(cx)));
    v.run_until_parked();
    v.update(|_, cx| {
        wizard.update(cx, |s, cx| {
            s.choose(Choice::Type, "demo.fan@1", cx);
            s.choose(Choice::Driver, "demo.fan_ascii", cx);
            assert!(s.status.contains("명시 허용"));
            s.choose(Choice::Transport, "serial", cx);
            s.discover(cx).unwrap();
        })
    });
    let Some(BenchCall::Discover(query, reply)) = peer.next_call() else {
        panic!("missing inventory request")
    };
    assert_eq!(
        (query.driver.as_str(), query.transport.as_str()),
        ("demo.fan_ascii", "serial")
    );
    let address = "serial:usb=FFFF:0001:EXAMPLE0001";
    assert!(
        reply
            .send(Ok(DiscoveryResult {
                issues: vec![hbs_station::DiscoveryIssue {
                    index: Some(2),
                    code: Some(13),
                    detail: Some("EXAMPLE original".into()),
                    ..hbs_station::DiscoveryIssue::new(
                        hbs_station::DiscoveryIssueKind::InterfaceOsError
                    )
                }],
                candidates: vec![DiscoveryCandidate {
                    address: address.into(),
                    hint: DiscoveryHint {
                        serial: Some("EXAMPLE0001".into()),
                        ..Default::default()
                    }
                }]
            }))
            .is_ok()
    );
    v.run_until_parked();
    v.update(|w, cx| {
        wizard.update(cx, |s, cx| {
            assert!(
                s.status
                    .contains("입출력 오류 · 인터페이스 2 · 코드 13 · EXAMPLE original")
            );
            s.choose(Choice::Address, address, cx);
            assert!(
                s.status.contains("EXAMPLE0001")
                    && s.status.contains("USB 시리얼 주소 · 실장비 미검증")
            );
            // The clues the system did not give are unknown, not absent (FR-UXB-22).
            assert!(
                s.status.contains(
                    "제조사 알 수 없음 · 모델 알 수 없음 · 시리얼 EXAMPLE0001 · 위치 알 수 없음"
                ),
                "{}",
                s.status
            );
            for (key, value) in [
                (Field::Dut, "board"),
                (Field::Bench, "desk"),
                (Field::Instance, "fan"),
                (Field::Role, "cooler"),
                (Field::IdentityKey, "serial"),
                (Field::IdentityValue, "EXAMPLE_APPROVED"),
                (Field::LimitKind, "speed"),
                (Field::LimitName, "speed_bound"),
                (Field::Max, "2500 rpm"),
            ] {
                s.inputs[key as usize]
                    .update(cx, |i, cx| i.set_value(value, w, cx))
                    .unwrap();
            }
            s.add(cx).unwrap();
        })
    });
    v.run_until_parked();
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    v.update(|_, cx| {
        wizard.update(cx, |s, cx| {
            assert_eq!(s.roles.len(), 1, "{}", s.status);
            let mut devices = s.devices.clone();
            devices[0].address = "tcp:127.0.0.1:65536".into();
            let invalid = hbs_workspace::BenchSetup {
                dut: hbs_schema::Name::new("board").unwrap(),
                bench: hbs_schema::Name::new("desk").unwrap(),
                devices,
                roles: s.roles.clone(),
            };
            assert_eq!(
                invalid
                    .compose(&s.ready(cx).unwrap(), hbs_workspace::Language::Korean)
                    .unwrap_err(),
                "장비 주소 · tcp:127.0.0.1:65536 · 포트 번호가 범위 밖"
            );
            s.save(cx).unwrap();
        })
    });
    v.run_until_parked();
    let dut = fs::read_to_string(folder.join("board.dut.toml")).unwrap();
    let bench = fs::read_to_string(folder.join("desk.bench.toml")).unwrap();
    assert_eq!(
        dut,
        "schema = 1\nname = \"board\"\n\n[role.cooler]\ntype = \"demo.fan\"\n[role.cooler.limits]\nspeed = \"speed_bound\"\n\n[limit.speed_bound]\nmax = \"2500 rpm\"\n"
    );
    assert_eq!(
        bench,
        "schema = 1\nname = \"desk\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\naddress = \"serial:usb=FFFF:0001:EXAMPLE0001\"\nexpect = { serial = \"EXAMPLE_APPROVED\" }\n\n[wiring]\ncooler = \"fan\"\n"
    );
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    assert!(peer.next_call().is_none());

    // The bytes the wizard writes do not follow the screen language (ADR 0037 A.5): the two
    // texts of one setup composed in English and in Korean are the written files, byte for byte.
    v.update(|_, cx| {
        wizard.update(cx, |s, cx| {
            let setup = hbs_workspace::BenchSetup {
                dut: hbs_schema::Name::new("board").unwrap(),
                bench: hbs_schema::Name::new("desk").unwrap(),
                devices: s.devices.clone(),
                roles: s.roles.clone(),
            };
            let ready = s.ready(cx).unwrap();
            for language in [
                hbs_workspace::Language::English,
                hbs_workspace::Language::Korean,
            ] {
                let texts = setup.compose(&ready, language).unwrap();
                assert_eq!(
                    (
                        texts.dut_file.as_bytes(),
                        texts.dut.as_bytes(),
                        texts.bench_file.as_bytes(),
                        texts.bench.as_bytes()
                    ),
                    (
                        b"board.dut.toml".as_slice(),
                        dut.as_bytes(),
                        b"desk.bench.toml".as_slice(),
                        bench.as_bytes()
                    ),
                    "{language:?}"
                );
            }
        })
    });

    // The two files' save states are drawn in the window's language and follow a change of it
    // (S7-LANG3; `저장됨` is the declared pair of `Saved`, `ux.md` 3).
    let look = v.update(|_, cx| wizard.read(cx).look.clone());
    for (lang, saved, other) in [
        (hbs_ui::UiLanguage::Korean, "저장됨", "Saved"),
        (hbs_ui::UiLanguage::English, "Saved", "저장됨"),
    ] {
        v.update(|_, cx| look.update(cx, |a, cx| a.set_language(lang, cx)));
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        let states = |word: &str| {
            format!(
                "{} · {word}\n{} · {word}",
                folder.join("board.dut.toml").display(),
                folder.join("desk.bench.toml").display()
            )
        };
        let painted = |v: &mut VisualTestContext, text: &str| {
            let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
            v.debug_bounds(selector).is_some()
        };
        assert!(
            painted(&mut v, &states(saved)),
            "{lang:?} {}",
            states(saved)
        );
        assert!(
            !painted(&mut v, &states(other)),
            "{lang:?} {}",
            states(other)
        );
    }
}
#[gpui::test]
fn an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("setup-create-conflict");
    let bench = root.join("desk.bench.toml");
    fs::write(&bench, b"foreign").unwrap();
    let docs = cx.new(Documents::new);
    let writer = cx.new(|cx| {
        SetupWrite::new(
            docs.clone(),
            &root,
            hbs_workspace::SetupTexts {
                dut_file: "board.dut.toml".into(),
                dut: "schema = 1".into(),
                bench_file: "desk.bench.toml".into(),
                bench: "schema = 1".into(),
            },
            cx,
        )
    });
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    // A failed save names its cause in each language; the path is the file's own.
    let failed = writer.read_with(cx, |w, _| {
        [
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean,
        ]
        .map(|language| w.states_in(language)[1].1.clone())
    });
    assert!(failed[0].starts_with("Save failed · "), "{}", failed[0]);
    assert!(failed[1].starts_with("저장 실패 · "), "{}", failed[1]);
    assert_eq!(fs::read(&bench).unwrap(), b"foreign");
    assert!(!root.join("board.dut.toml").exists());
    assert!(writer.read_with(cx, |w, _| w.can_retry()));
    fs::rename(&bench, root.join("original")).unwrap();
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    assert_eq!(fs::read(&bench).unwrap(), b"schema = 1");
    assert_eq!(
        fs::read(root.join("board.dut.toml")).unwrap(),
        b"schema = 1"
    );
    assert_eq!(fs::read(root.join("original")).unwrap(), b"foreign");
    assert!(!writer.read_with(cx, |w, _| w.can_retry()));
}
