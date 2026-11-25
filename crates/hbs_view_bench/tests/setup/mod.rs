use super::*;
use gpui::{Focusable, TestAppContext, VisualTestContext, px, size};
use hbs_station::{
    DiscoveryHint, Station,
    fixtures::{BenchBarrier, BenchCall, DiscoveryResult, attach_bench},
};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};
use std::fs;

/// The demo pack's project (a fan type with the limit kind `speed` and no groups, one driver on
/// `serial` and `tcp`), an empty product place and an empty trust store.
struct Rig {
    folder: PathBuf,
    trust: PathBuf,
    regs: Entity<Registries>,
    peer: BenchBarrier,
    services: BenchEditorServices,
}
fn rig(cx: &mut TestAppContext, name: &str) -> Rig {
    let root = hbs_testkit::scratch_dir(name);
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
    Rig {
        folder,
        trust,
        regs: regs.clone(),
        peer,
        services: BenchEditorServices {
            documents: docs,
            registries: regs,
            station,
        },
    }
}
fn open(cx: &mut TestAppContext, rig: &Rig) -> (Entity<BenchSetupWizard>, VisualTestContext) {
    let services = rig.services.clone();
    let folder = rig.folder.clone();
    let win = cx.open_window(size(px(720.), px(680.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
        BenchSetupWizard::new(services, Arc::from(folder), look, w, cx)
    });
    let wizard = win.root(cx).unwrap();
    let v = VisualTestContext::from_window(win.into(), cx);
    (wizard, v)
}
fn type_in(
    v: &mut VisualTestContext,
    wizard: &Entity<BenchSetupWizard>,
    field: SetupField,
    text: &str,
) {
    v.update(|w, cx| {
        let input = wizard.read(cx).input(field);
        input.update(cx, |i, cx| i.set_value(text, w, cx)).unwrap();
    });
}
fn next(v: &mut VisualTestContext, wizard: &Entity<BenchSetupWizard>) {
    v.update(|w, cx| wizard.update(cx, |s, cx| s.next(w, cx)));
    v.run_until_parked();
}
fn step(v: &mut VisualTestContext, wizard: &Entity<BenchSetupWizard>) -> SetupStep {
    v.update(|_, cx| wizard.read(cx).step())
}
fn message(v: &mut VisualTestContext, wizard: &Entity<BenchSetupWizard>) -> String {
    v.update(|_, cx| wizard.read(cx).message().to_owned())
}
fn offers(
    v: &mut VisualTestContext,
    wizard: &Entity<BenchSetupWizard>,
    field: SetupField,
) -> Vec<(String, Option<String>, Option<String>)> {
    v.update(|_, cx| {
        wizard
            .read(cx)
            .offers(field, cx)
            .into_iter()
            .map(|o| (o.name, o.detail, o.refused))
            .collect()
    })
}

/// The wizard of FR-UXB-21: the steps in the design's order, each picker offering what the
/// registry declares for the choices before it and what the discovery found, a value in no list
/// refused at its step with the reason, the values kept when going back, and the two files the
/// writer composes compared with the hand-written reference (`fixtures/s9/bench_wizard`).
/// Catches a wizard that lays its fields out on one screen again (no step), a picker that offers
/// nothing or names the meaning of a name, a typed name accepted at its step and refused only on
/// save, a back step that empties fields, and bytes that drift from the reference.
#[gpui::test]
fn wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery(
    cx: &mut TestAppContext,
) {
    let rig = rig(cx, "bench-wizard");
    let (wizard, mut v) = open(cx, &rig);
    let cancelled = std::rc::Rc::new(std::cell::Cell::new(0));
    // Escape in the type's field, its list closed, closes the wizard.
    v.update(|w, cx| {
        let count = cancelled.clone();
        wizard.update(cx, |s, cx| {
            cx.subscribe(&wizard, move |_, _, e: &SetupWizardEvent, _| {
                if matches!(e, SetupWizardEvent::Cancel) {
                    count.set(count.get() + 1)
                }
            })
            .detach();
            s.input(SetupField::Type)
                .read(cx)
                .focus_handle(cx)
                .focus(w, cx);
        });
    });
    v.simulate_keystrokes("escape");
    v.run_until_parked();
    assert_eq!(cancelled.get(), 1);

    // Step 1: the registry's types. A name it does not declare is refused at the step.
    assert_eq!(step(&mut v, &wizard), SetupStep::Type);
    assert_eq!(
        offers(&mut v, &wizard, SetupField::Type)
            .into_iter()
            .map(|o| o.0)
            .collect::<Vec<_>>(),
        ["demo.fan@1"]
    );
    type_in(&mut v, &wizard, SetupField::Type, "demo.pump@1");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Type);
    assert_eq!(
        message(&mut v, &wizard),
        "장비 타입 · 쓸 수 없음(레지스트리가 선언한 타입이 아님)"
    );
    type_in(&mut v, &wizard, SetupField::Type, "demo.fan@1");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);

    // Step 2: the drivers of that type, a driver of a pack this PC does not allow offered with
    // its state and refused.
    let drivers = offers(&mut v, &wizard, SetupField::Driver);
    assert_eq!(drivers.len(), 1);
    assert_eq!(drivers[0].0, "demo.fan_ascii");
    assert_eq!(drivers[0].2.as_deref(), Some("허용 안 됨"));
    type_in(&mut v, &wizard, SetupField::Driver, "demo.fan_ascii");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    assert_eq!(
        message(&mut v, &wizard),
        "드라이버 · 쓸 수 없음(허용 안 됨)"
    );
    fs::write(
        rig.trust.join("trust.json"),
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    )
    .unwrap();
    v.update(|_, cx| rig.regs.update(cx, |r, cx| r.reload(cx)));
    v.run_until_parked();
    // The declarations changed: back to the first step, with what was typed kept.
    assert_eq!(step(&mut v, &wizard), SetupStep::Type);
    next(&mut v, &wizard);
    let drivers = offers(&mut v, &wizard, SetupField::Driver);
    assert!(
        drivers[0].1.as_deref().unwrap().contains("명시 허용"),
        "{drivers:?}"
    );
    assert_eq!(drivers[0].2, None);
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Address);

    // Step 3: the driver's transports; an undeclared one is refused. A TCP address, which no
    // driver enumerates, is typed and checked by the writer's composition at the step.
    let transports: Vec<_> = offers(&mut v, &wizard, SetupField::Transport)
        .into_iter()
        .map(|o| o.0)
        .collect();
    assert_eq!(transports, ["serial", "tcp"]);
    type_in(&mut v, &wizard, SetupField::Transport, "hid");
    type_in(&mut v, &wizard, SetupField::Address, "hid:usb=FFFF:0001");
    next(&mut v, &wizard);
    assert_eq!(
        message(&mut v, &wizard),
        "전송 · 쓸 수 없음(드라이버에 선언되지 않은 전송)"
    );
    type_in(&mut v, &wizard, SetupField::Transport, "tcp");
    type_in(&mut v, &wizard, SetupField::Address, "tcp:127.0.0.1:65536");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Address);
    assert_eq!(
        message(&mut v, &wizard),
        "장비 주소 · tcp:127.0.0.1:65536 · 포트 번호가 범위 밖"
    );
    assert!(rig.peer.next_call().is_none());

    // Discovery for the serial transport: read-only, its issues and clues kept as given.
    type_in(&mut v, &wizard, SetupField::Transport, "serial");
    v.update(|_, cx| wizard.update(cx, |s, cx| s.discover(cx).unwrap()));
    let Some(BenchCall::Discover(query, reply)) = rig.peer.next_call() else {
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
    let status = message(&mut v, &wizard);
    assert!(
        status.contains("입출력 오류 · 인터페이스 2 · 코드 13 · EXAMPLE original"),
        "{status}"
    );
    // The clues the system did not give are unknown, not absent (FR-UXB-22).
    assert_eq!(
        offers(&mut v, &wizard, SetupField::Address),
        [(
            address.to_owned(),
            Some(
                "탐색 단서 · 제조사 알 수 없음 · 모델 알 수 없음 · 시리얼 EXAMPLE0001 · 위치 알 수 없음 · USB 시리얼 주소 · 실장비 미검증"
                    .to_owned()
            ),
            None
        )]
    );
    // An address the discovery did not find is refused at the step.
    type_in(
        &mut v,
        &wizard,
        SetupField::Address,
        "serial:usb=FFFF:0002:EXAMPLE0002",
    );
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Address);
    assert_eq!(
        message(&mut v, &wizard),
        "주소 · 쓸 수 없음(이 드라이버와 전송으로 탐색한 주소가 아님)"
    );
    type_in(&mut v, &wizard, SetupField::Address, address);
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Identity);

    // Step 4: the clues of the chosen address are offered as expected values; the person types
    // what the device must have.
    assert_eq!(
        offers(&mut v, &wizard, SetupField::IdentityValue),
        [(
            "EXAMPLE0001".to_owned(),
            Some("탐색 단서 · 시리얼".to_owned()),
            None
        )]
    );
    for (field, value) in [
        (SetupField::Device, "fan"),
        (SetupField::IdentityKey, "serial"),
        (SetupField::IdentityValue, "EXAMPLE_APPROVED"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Role);

    // Back to the first step: every field keeps its text, and the steps pass again.
    v.update(|w, cx| wizard.update(cx, |s, cx| s.back_to(SetupStep::Type, w, cx)));
    assert_eq!(step(&mut v, &wizard), SetupStep::Type);
    for (field, kept) in [
        (SetupField::Type, "demo.fan@1"),
        (SetupField::Driver, "demo.fan_ascii"),
        (SetupField::Transport, "serial"),
        (SetupField::Address, address),
        (SetupField::Device, "fan"),
        (SetupField::IdentityValue, "EXAMPLE_APPROVED"),
    ] {
        let text = v.update(|_, cx| wizard.read(cx).input(field).read(cx).value().to_owned());
        assert_eq!(text, kept, "{field:?}");
    }
    for _ in 0..4 {
        next(&mut v, &wizard);
    }
    assert_eq!(step(&mut v, &wizard), SetupStep::Role);

    // Step 5: the type's limit kinds and the driver's groups; others are refused at the step.
    assert_eq!(
        offers(&mut v, &wizard, SetupField::LimitKind),
        [("speed".to_owned(), None, None)]
    );
    assert!(offers(&mut v, &wizard, SetupField::Groups).is_empty());
    for (field, value) in [
        (SetupField::Dut, "board"),
        (SetupField::Bench, "desk"),
        (SetupField::Role, "cooler"),
        (SetupField::Groups, "protection"),
        (SetupField::LimitKind, "torque"),
        (SetupField::LimitName, "speed_bound"),
        (SetupField::Max, "2500 rpm"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err()));
    assert_eq!(
        refused,
        "필요한 그룹 · 쉼표 구분 · 쓸 수 없음(드라이버가 선언하지 않은 그룹 protection)"
    );
    type_in(&mut v, &wizard, SetupField::Groups, "");
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err()));
    assert_eq!(
        refused,
        "한계 종류 · 선택 · 쓸 수 없음(타입이 선언하지 않은 한계 종류 torque)"
    );
    type_in(&mut v, &wizard, SetupField::LimitKind, "speed");
    v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap()));
    v.run_until_parked();
    assert_eq!(fs::read_dir(&rig.folder).unwrap().count(), 0);
    v.update(|_, cx| {
        wizard.update(cx, |s, cx| {
            assert_eq!(s.roles.len(), 1, "{}", s.status);
            s.save(cx).unwrap();
        })
    });
    v.run_until_parked();
    // The bytes of the hand-written reference.
    let dut = fs::read(rig.folder.join("board.dut.toml")).unwrap();
    let bench = fs::read(rig.folder.join("desk.bench.toml")).unwrap();
    assert_eq!(
        dut,
        include_bytes!("../../../../fixtures/s9/bench_wizard/board.dut.toml")
    );
    assert_eq!(
        bench,
        include_bytes!("../../../../fixtures/s9/bench_wizard/desk.bench.toml")
    );
    assert_eq!(fs::read_dir(&rig.folder).unwrap().count(), 2);
    assert!(rig.peer.next_call().is_none());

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
                        dut.as_slice(),
                        b"desk.bench.toml".as_slice(),
                        bench.as_slice()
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
        (UiLanguage::Korean, "저장됨", "Saved"),
        (UiLanguage::English, "Saved", "저장됨"),
    ] {
        v.update(|_, cx| look.update(cx, |a, cx| a.set_language(lang, cx)));
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        let states = |word: &str| {
            format!(
                "{} · {word}\n{} · {word}",
                rig.folder.join("board.dut.toml").display(),
                rig.folder.join("desk.bench.toml").display()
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

/// A picker is the kit's combo box: typing opens its list of the declared names, searched by
/// the text, and Down and Enter choose one into the field, the list closed. Only the step on
/// screen is drawn, and a later step cannot be reached from the step strip. Catches the fields
/// as plain text again, a list that is not searched, a step strip that skips [Next], and the
/// fields of every step drawn at once.
#[gpui::test]
fn a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn(cx: &mut TestAppContext) {
    let rig = rig(cx, "bench-wizard-keys");
    fs::write(
        rig.trust.join("trust.json"),
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    )
    .unwrap();
    cx.update(|cx| rig.regs.update(cx, |r, cx| r.reload(cx)));
    cx.run_until_parked();
    cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
    let (wizard, mut v) = open(cx, &rig);
    let combo = v.update(|_, cx| wizard.read(cx).picker(SetupField::Type).unwrap());
    // The test window starts inactive; a list opens only in an active window.
    v.update(|w, _| w.activate_window());
    let draw = |v: &mut VisualTestContext| {
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        v.run_until_parked();
    };
    draw(&mut v);
    v.update(|w, cx| w.focus(&combo.read(cx).focus_handle(cx), cx));
    draw(&mut v);
    v.simulate_input("FAN");
    draw(&mut v);
    assert!(v.update(|_, cx| combo.read(cx).is_open()));
    let painted: Vec<_> = v.update(|_, cx| {
        combo
            .read(cx)
            .frame()
            .rows
            .iter()
            .map(|r| (r.candidate.label.to_string(), r.candidate.matches.clone()))
            .collect()
    });
    assert_eq!(
        painted.first(),
        Some(&(
            "demo.fan@1".to_owned(),
            std::iter::once(5..8).collect::<Vec<_>>()
        ))
    );
    v.simulate_keystrokes("down enter");
    v.run_until_parked();
    assert!(!v.update(|_, cx| combo.read(cx).is_open()));
    assert_eq!(
        v.update(|_, cx| wizard
            .read(cx)
            .input(SetupField::Type)
            .read(cx)
            .value()
            .to_owned()),
        "demo.fan@1"
    );
    // The type's field is drawn, the driver's is not (the strip's button is `2 드라이버`); the
    // later steps say why they are off.
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert!(v.debug_bounds("text:1 장비 타입").is_some());
    assert!(v.debug_bounds("text:장비 타입").is_some());
    assert!(v.debug_bounds("text:드라이버").is_none());
    assert!(
        v.debug_bounds("setup-step-2-unavailable:쓸 수 없음(앞 단계를 먼저 마쳐야 함)")
            .is_some()
    );
    let Some(next) = v.debug_bounds("text:다음") else {
        panic!("no [다음]");
    };
    v.simulate_click(next.center(), gpui::Modifiers::none());
    v.run_until_parked();
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert!(v.debug_bounds("text:드라이버").is_some());
    assert!(v.debug_bounds("text:장비 타입").is_none());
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
