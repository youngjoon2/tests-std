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
    rig_of(
        cx,
        name,
        &[],
        &[
            (
                ".hbstudio/packs/demo/pack.toml",
                include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml"),
            ),
            (
                ".hbstudio/packs/demo/fan.driver.toml",
                include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml"),
            ),
            (
                ".hbstudio/packs/demo/types/fan.type.toml",
                include_bytes!(
                    "../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"
                ),
            ),
            (
                ".hbstudio/packs/demo/commands/fan.hbt",
                include_bytes!(
                    "../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt"
                ),
            ),
            (
                "hbstudio.toml",
                include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml"),
            ),
        ],
        None,
    )
}
/// The example project's pack `acme.relay8` (FX-WIZ2: `channels = { first = 1, count = 8 }`,
/// `identify = "none"`, design 14), allowed by a trust record of its listed digest as
/// `fixtures/s2/digests/registry.txt` gives it, over the frozen std 0.3.0 product place (its
/// `relay@1` lets a role name the safe position `open` or `closed`, no default).
fn relay_rig(cx: &mut TestAppContext, name: &str) -> Rig {
    rig_of(cx, name, &FROZEN_STD, &RELAY_PROJECT, Some(RELAY_TRUST))
}
/// The frozen std 0.3.0 product place of [`relay_rig`] (its types include `debugger@1`).
const FROZEN_STD: [(&str, &[u8]); 7] = [
    (
        "std/pack.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/pack.toml"),
    ),
    (
        "std/types/can.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/can.type.toml"),
    ),
    (
        "std/types/console.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/console.type.toml"),
    ),
    (
        "std/types/debugger.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/debugger.type.toml"),
    ),
    (
        "std/types/raw.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/raw.type.toml"),
    ),
    (
        "std/types/relay.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/relay.type.toml"),
    ),
    (
        "std/types/supply.type.toml",
        include_bytes!("../../../../fixtures/s4/frozen-product/packs/std/types/supply.type.toml"),
    ),
];
/// The example project with its pack `acme.relay8` of [`relay_rig`].
const RELAY_PROJECT: [(&str, &[u8]); 3] = [
    (
        "hbstudio.toml",
        include_bytes!("../../../../fixtures/s2/example/hbstudio.toml"),
    ),
    (
        ".hbstudio/packs/acme.relay8/pack.toml",
        include_bytes!("../../../../fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml"),
    ),
    (
        ".hbstudio/packs/acme.relay8/relay8.driver.toml",
        include_bytes!(
            "../../../../fixtures/s2/example/.hbstudio/packs/acme.relay8/relay8.driver.toml"
        ),
    ),
];
/// The trust record that allows `acme.relay8` for its listed digest.
const RELAY_TRUST: &[u8] = br#"{"store_revision":1,"admissions":[{"pack_name":"acme.relay8","pack_version":"0.1.0","pack_place":"project","listed_digest":"sha256:fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05","interpreter_path":null}]}"#;
/// A project folder of the files `project`, a product place of the files `product` (paths below
/// each), a trust store holding `trust` when given, the registry over them and the station's
/// hand-driven peer; the wizard writes into an empty `workspace` folder.
fn rig_of(
    cx: &mut TestAppContext,
    name: &str,
    product: &[(&str, &[u8])],
    project: &[(&str, &[u8])],
    trust_record: Option<&[u8]>,
) -> Rig {
    let root = hbs_testkit::scratch_dir(name);
    let registry_project = root.join("registry-project");
    fs::create_dir(root.join("product")).unwrap();
    let trust = root.join("machine");
    fs::create_dir(&trust).unwrap();
    for (base, files) in [
        (root.join("product"), product),
        (registry_project.clone(), project),
    ] {
        for (relative, bytes) in files {
            let path = base.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    if let Some(record) = trust_record {
        fs::write(trust.join("trust.json"), record).unwrap();
    }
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
    v.update(|_, cx| wizard.read(cx).message(cx).to_owned())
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
/// save, a back step that empties fields, and bytes that drift from the reference. FX-WIZ2: an
/// identity field, a channel or a safe position the declarations do not have, accepted (before,
/// they were text fields that took any name).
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
    // what the device must have. The identity fields are those the driver's identity reply
    // captures (`DEMO,{serial}`); another is refused at the step (FX-WIZ2).
    assert_eq!(
        offers(&mut v, &wizard, SetupField::IdentityValue),
        [(
            "EXAMPLE0001".to_owned(),
            Some("탐색 단서 · 시리얼".to_owned()),
            None
        )]
    );
    assert_eq!(
        offers(&mut v, &wizard, SetupField::IdentityKey),
        [(
            "serial".to_owned(),
            Some("신원 항목 · demo.fan_ascii".to_owned()),
            None
        )]
    );
    for (field, value) in [
        (SetupField::Device, "fan"),
        (SetupField::IdentityKey, "maker"),
        (SetupField::IdentityValue, "EXAMPLE_APPROVED"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Identity);
    assert_eq!(
        message(&mut v, &wizard),
        "기대 신원 항목 · 쓸 수 없음(드라이버가 선언하지 않은 신원 항목 maker)"
    );
    type_in(&mut v, &wizard, SetupField::IdentityKey, "serial");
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

    // Step 5: the type's limit kinds and safe positions, the driver's channels and groups; others
    // are refused at the step, in the order of the fields. The demo driver declares no channel and
    // the fan one fixed safe state, so neither list has a name (FX-WIZ2).
    assert_eq!(
        offers(&mut v, &wizard, SetupField::LimitKind),
        [("speed".to_owned(), None, None)]
    );
    assert!(offers(&mut v, &wizard, SetupField::Groups).is_empty());
    assert!(offers(&mut v, &wizard, SetupField::Route).is_empty());
    assert!(offers(&mut v, &wizard, SetupField::Safe).is_empty());
    for (field, value) in [
        (SetupField::Dut, "board"),
        (SetupField::Bench, "desk"),
        (SetupField::Role, "cooler"),
        (SetupField::Route, "1"),
        (SetupField::Groups, "protection"),
        (SetupField::Safe, "stopped"),
        (SetupField::LimitKind, "torque"),
        (SetupField::LimitName, "speed_bound"),
        (SetupField::Max, "2500 rpm"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
    assert_eq!(
        refused,
        "끝점·채널 · 선택 · 쓸 수 없음(드라이버가 선언하지 않은 끝점·채널 1)"
    );
    type_in(&mut v, &wizard, SetupField::Route, "");
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
    assert_eq!(
        refused,
        "필요한 그룹 · 쉼표 구분 · 쓸 수 없음(드라이버가 선언하지 않은 그룹 protection)"
    );
    type_in(&mut v, &wizard, SetupField::Groups, "");
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
    assert_eq!(
        refused,
        "안전 위치 · 선택 · 쓸 수 없음(타입이 선언하지 않은 안전 위치 stopped)"
    );
    type_in(&mut v, &wizard, SetupField::Safe, "");
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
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
            assert_eq!(s.roles.len(), 1, "{:?}", s.status);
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

/// FX-WIZ2 (FR judgment 96 on the FX-WIZ requests 1 and 2): the expected identity field, the
/// endpoint or channel and the safe position are pickers of the declarations. With the example
/// project's `acme.relay8` (channels 1 to 8, no identity query) and std's `relay@1` (safe
/// positions `open`, `closed`): no identity field is offered and one typed is refused at its step;
/// the channels are offered by their decimal names and the safe positions by their words, a name
/// in neither list refused at the role step; the chosen channel and position are the files'
/// wiring `relay1.3` and `safe = "open"`. Catches the three as text fields again (any name taken),
/// a channel list made from the descriptor's numbers wrongly (`9`, `03`), and an identity field
/// accepted for a driver that cannot be asked one.
#[gpui::test]
fn declared_channels_and_safe_positions_are_picked_and_an_identity_without_a_query_is_refused(
    cx: &mut TestAppContext,
) {
    let rig = relay_rig(cx, "bench-wizard-relay");
    let (wizard, mut v) = open(cx, &rig);
    for field in [SetupField::IdentityKey, SetupField::Route, SetupField::Safe] {
        assert!(field.picks(), "{field:?}");
        assert!(
            v.update(|_, cx| wizard.read(cx).picker(field)).is_some(),
            "{field:?}"
        );
    }
    type_in(&mut v, &wizard, SetupField::Type, "relay@1");
    next(&mut v, &wizard);
    assert_eq!(
        step(&mut v, &wizard),
        SetupStep::Driver,
        "{}",
        message(&mut v, &wizard)
    );
    let drivers = offers(&mut v, &wizard, SetupField::Driver);
    assert_eq!(
        drivers
            .iter()
            .map(|d| (d.0.as_str(), d.2.as_deref()))
            .collect::<Vec<_>>(),
        [("acme.relay8", None)]
    );
    type_in(&mut v, &wizard, SetupField::Driver, "acme.relay8");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Address);
    type_in(&mut v, &wizard, SetupField::Transport, "serial");
    v.update(|_, cx| wizard.update(cx, |s, cx| s.discover(cx).unwrap()));
    let Some(BenchCall::Discover(query, reply)) = rig.peer.next_call() else {
        panic!("missing inventory request")
    };
    assert_eq!(
        (query.driver.as_str(), query.transport.as_str()),
        ("acme.relay8", "serial")
    );
    let address = "serial:usb=FFFF:0002:EXAMPLE0002";
    assert!(
        reply
            .send(Ok(DiscoveryResult {
                issues: vec![],
                candidates: vec![DiscoveryCandidate {
                    address: address.into(),
                    hint: DiscoveryHint::default(),
                }]
            }))
            .is_ok()
    );
    v.run_until_parked();
    type_in(&mut v, &wizard, SetupField::Address, address);
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Identity);

    // `identify = "none"`: no identity field to pick, and one typed is refused at the step.
    assert!(offers(&mut v, &wizard, SetupField::IdentityKey).is_empty());
    for (field, value) in [
        (SetupField::Device, "relay1"),
        (SetupField::IdentityKey, "serial"),
        (SetupField::IdentityValue, "EXAMPLE0002"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Identity);
    assert_eq!(
        message(&mut v, &wizard),
        "기대 신원 항목 · 쓸 수 없음(드라이버가 신원 질의를 선언하지 않음)"
    );
    type_in(&mut v, &wizard, SetupField::IdentityKey, "");
    type_in(&mut v, &wizard, SetupField::IdentityValue, "");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Role);

    // The channels `first = 1, count = 8` by their names; the type's safe positions.
    let channels = offers(&mut v, &wizard, SetupField::Route);
    assert_eq!(
        channels.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(),
        ["1", "2", "3", "4", "5", "6", "7", "8"]
    );
    assert!(
        channels
            .iter()
            .all(|c| c.1.as_deref() == Some("채널 · acme.relay8") && c.2.is_none()),
        "{channels:?}"
    );
    assert_eq!(
        offers(&mut v, &wizard, SetupField::Safe),
        [
            ("open".to_owned(), None, None),
            ("closed".to_owned(), None, None)
        ]
    );
    for (field, value) in [
        (SetupField::Dut, "board"),
        (SetupField::Bench, "desk"),
        (SetupField::Role, "ign"),
        (SetupField::Route, "9"),
        (SetupField::Safe, "open"),
    ] {
        type_in(&mut v, &wizard, field, value);
    }
    for route in ["9", "03", "0", "ep1.3"] {
        type_in(&mut v, &wizard, SetupField::Route, route);
        let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
        assert_eq!(
            refused,
            format!("끝점·채널 · 선택 · 쓸 수 없음(드라이버가 선언하지 않은 끝점·채널 {route})")
        );
    }
    type_in(&mut v, &wizard, SetupField::Route, "3");
    type_in(&mut v, &wizard, SetupField::Safe, "leave");
    let refused = v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap_err().korean));
    assert_eq!(
        refused,
        "안전 위치 · 선택 · 쓸 수 없음(타입이 선언하지 않은 안전 위치 leave)"
    );
    type_in(&mut v, &wizard, SetupField::Safe, "open");
    v.update(|_, cx| wizard.update(cx, |s, cx| s.add(cx).unwrap()));
    v.run_until_parked();
    v.update(|_, cx| {
        wizard.update(cx, |s, cx| {
            assert_eq!(s.roles.len(), 1, "{:?}", s.status);
            s.save(cx).unwrap();
        })
    });
    v.run_until_parked();
    // The chosen channel is the wiring's last segment and the position the role's `safe`.
    assert_eq!(
        fs::read_to_string(rig.folder.join("board.dut.toml")).unwrap(),
        "schema = 1\nname = \"board\"\n\n[role.ign]\ntype = \"relay\"\nsafe = \"open\"\n"
    );
    assert_eq!(
        fs::read_to_string(rig.folder.join("desk.bench.toml")).unwrap(),
        "schema = 1\nname = \"desk\"\n\n[device.relay1]\ndriver = \"acme.relay8\"\naddress = \"serial:usb=FFFF:0002:EXAMPLE0002\"\n\n[wiring]\nign = \"relay1.3\"\n"
    );
    assert!(rig.peer.next_call().is_none());
}

/// FX-WIZ2: the safe positions a type lets a role name are offered in file order with the
/// default marked in the window's language (the std debugger's shape: `leave` by default); a type
/// with no positions to name offers none. Catches a lost or misplaced default mark.
#[test]
fn the_safe_positions_are_offered_with_the_default_marked() {
    let word = |w: &str| Name::new(w).unwrap();
    let by_role = SafeDecl::ByRole {
        positions: ["halt", "leave"]
            .map(|w| SafePosition {
                word: word(w),
                reach: None,
            })
            .into(),
        default: Some(word("leave")),
    };
    for (lang, mark) in [
        (UiLanguage::Korean, "기본"),
        (UiLanguage::English, "Default"),
    ] {
        let offered: Vec<_> = safe_offers(lang, &by_role)
            .into_iter()
            .map(|o| (o.name, o.detail, o.refused))
            .collect();
        assert_eq!(
            offered,
            [
                ("halt".to_owned(), None, None),
                ("leave".to_owned(), Some(mark.to_owned()), None)
            ]
        );
    }
    assert!(safe_offers(UiLanguage::Korean, &SafeDecl::None).is_empty());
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
    assert!(failed[0].starts_with("Could not save · "), "{}", failed[0]);
    assert!(failed[1].starts_with("저장하지 못함 · "), "{}", failed[1]);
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

/// BB3-UI F1 (`ux.md` 4, J57): a step whose rows are taller than the dialog's body (a low window
/// gives the body 55 % of its height) scrolls the body with the kit's vertical bar over the
/// body; a window that holds the rows shows none. Catches the body that scrolled without a bar
/// before.
#[gpui::test]
fn a_body_lower_than_its_rows_shows_the_kit_bar(cx: &mut TestAppContext) {
    let rig = rig(cx, "bench-wizard-bar");
    let (wizard, mut v) = open(cx, &rig);
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert!(v.update(|_, cx| wizard.read(cx).body_bar.frame()).is_none());
    v.simulate_resize(size(px(720.), px(160.)));
    v.update(|w, cx| w.draw(cx).clear(cx));
    let frame = v
        .update(|_, cx| wizard.read(cx).body_bar.frame())
        .expect("a low body scrolls with a bar");
    let body = v.debug_bounds("bench-setup-body").unwrap();
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.top() >= body.top() && frame.track.bottom() <= body.bottom(),
        "{frame:?} outside {body:?}"
    );
}

/// The relay rig with the debugger pack template `templates/rsp_debugger` copied into the
/// project's pack place under its pack id, as the manual and the guidance say, a stand-in for
/// the driver beside it, and no trust record for it.
fn debugger_rig(cx: &mut TestAppContext, name: &str) -> Rig {
    let mut project = RELAY_PROJECT.to_vec();
    project.extend([
        (
            ".hbstudio/packs/example.rsp_debugger/pack.toml",
            include_bytes!("../../../../templates/rsp_debugger/pack.toml").as_slice(),
        ),
        (
            ".hbstudio/packs/example.rsp_debugger/target.toml",
            include_bytes!("../../../../templates/rsp_debugger/target.toml").as_slice(),
        ),
        (
            ".hbstudio/packs/example.rsp_debugger/conformance-target.toml",
            include_bytes!("../../../../templates/rsp_debugger/conformance-target.toml").as_slice(),
        ),
        (
            ".hbstudio/packs/example.rsp_debugger/hbs-driver-gdb.exe",
            b"stand-in for hbs-driver-gdb.exe".as_slice(),
        ),
    ]);
    rig_of(cx, name, &FROZEN_STD, &project, Some(RELAY_TRUST))
}

fn guidance(
    v: &mut VisualTestContext,
    wizard: &Entity<BenchSetupWizard>,
) -> Option<(String, String)> {
    v.update(|_, cx| {
        wizard
            .read(cx)
            .debugger
            .as_ref()
            .map(|g| (g.word.to_string(), g.install.to_string()))
    })
}

/// Whether the wizard draws the guidance now.
fn guidance_drawn(v: &mut VisualTestContext) -> bool {
    v.update(|w, cx| w.draw(cx).clear(cx));
    v.debug_bounds("bench-setup-debugger-pack").is_some()
}

/// ONB-2 (IMP-003): the type the product's debugger pack templates implement (`debugger@1`, of
/// the frozen std) while no pack declares a driver of it. The Driver step offers no driver and
/// shows, in the window's language, the fixed word `디버거 팩 없음` / `No debugger pack` with
/// how to install a template of the app folder; [Next] refuses with the word, empty or with a
/// name typed. The same wizard on `relay@1`, whose driver the project's pack declares, shows no
/// guidance, and the guidance is drawn on the Driver step only. Catches guidance that is
/// missing, names another place, shows for a type that has a driver, stays in the old language
/// after the language changes, or is not drawn.
#[gpui::test]
fn the_driver_step_says_no_debugger_pack_and_how_to_install_one(cx: &mut TestAppContext) {
    let rig = relay_rig(cx, "bench-wizard-debugger");
    let (wizard, mut v) = open(cx, &rig);
    let korean = (
        "디버거 팩 없음".to_owned(),
        "설치: 앱 폴더의 템플릿 하나를 프로젝트의 .hbstudio\\packs\\ 아래 팩 id의 폴더로 복사하고(templates\\rsp_debugger\\ → example.rsp_debugger\\ · GDB 원격 서버, templates\\t32_debugger\\ → example.t32_debugger\\ · TRACE32), target.toml에 타깃을 적고 팩 관리자에서 허용하세요. 그 드라이버의 장비는 이 마법사가 고르지 않으니 벤치 파일에 적으세요(설명서 「디버거 팩」)".to_owned(),
    );
    let english = (
        "No debugger pack".to_owned(),
        "To install: copy a template of the app folder to the folder of its pack id below the project's .hbstudio\\packs\\ (templates\\rsp_debugger\\ → example.rsp_debugger\\ · GDB remote server, templates\\t32_debugger\\ → example.t32_debugger\\ · TRACE32), declare the target in target.toml and allow the pack in the pack manager; then write the device of its driver in the bench file, which this wizard does not offer (manual, \"Debugger packs\")".to_owned(),
    );

    // A type with a driver: no guidance.
    type_in(&mut v, &wizard, SetupField::Type, "relay@1");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    assert_eq!(guidance(&mut v, &wizard), None);
    assert!(!guidance_drawn(&mut v));

    // The debugger type with no driver: nothing offered, the word and the way, drawn.
    v.update(|w, cx| wizard.update(cx, |s, cx| s.back_to(SetupStep::Type, w, cx)));
    type_in(&mut v, &wizard, SetupField::Type, "debugger@1");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    assert!(offers(&mut v, &wizard, SetupField::Driver).is_empty());
    assert_eq!(guidance(&mut v, &wizard), Some(korean.clone()));
    assert!(guidance_drawn(&mut v));
    for typed in ["", "example.rsp_debugger"] {
        type_in(&mut v, &wizard, SetupField::Driver, typed);
        next(&mut v, &wizard);
        assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
        assert_eq!(
            message(&mut v, &wizard),
            "드라이버 · 쓸 수 없음(디버거 팩 없음)"
        );
    }

    // The window's language changes: the guidance follows at once, and [Next] says the same.
    v.update(|_, cx| {
        let look = wizard.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(UiLanguage::English, cx));
    });
    v.run_until_parked();
    assert_eq!(guidance(&mut v, &wizard), Some(english));
    assert!(guidance_drawn(&mut v));
    next(&mut v, &wizard);
    assert_eq!(
        message(&mut v, &wizard),
        "Driver · Unavailable (No debugger pack)"
    );

    // Back on the type step the guidance is not drawn.
    v.update(|w, cx| wizard.update(cx, |s, cx| s.back_to(SetupStep::Type, w, cx)));
    assert!(!guidance_drawn(&mut v));
}

/// ONB-2: with the template copied into the project's pack place as the guidance says (and not
/// yet allowed on this PC), a pack of the registry declares a driver of the debugger type: no
/// `디버거 팩 없음`. Its driver is an executable driver, which the wizard's list does not hold
/// (the guidance sends the device to the bench file), so the list stays empty and [Next] asks
/// for a driver as before. Catches guidance that stays while a debugger pack is there, and a
/// pack the registry did not read (the case would then prove nothing).
#[gpui::test]
fn a_copied_debugger_template_ends_the_missing_pack_guidance(cx: &mut TestAppContext) {
    let rig = debugger_rig(cx, "bench-wizard-debugger-pack");
    let (wizard, mut v) = open(cx, &rig);
    let read = v.update(|_, cx| {
        let registries = wizard.read(cx).services.registries.read(cx);
        let state = registries.state();
        let RegistryState::Ready(ready) = state.as_ref() else {
            return None;
        };
        ready
            .snapshot()
            .registry
            .packs()
            .iter()
            .find(|p| p.id.as_str() == "example.rsp_debugger")
            .map(|p| (p.selected, p.state, p.drivers.len()))
    });
    assert_eq!(read, Some((true, hbs_catalog::PackState::NotEnabled, 1)));
    type_in(&mut v, &wizard, SetupField::Type, "debugger@1");
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    assert_eq!(guidance(&mut v, &wizard), None);
    assert!(!guidance_drawn(&mut v));
    assert!(offers(&mut v, &wizard, SetupField::Driver).is_empty());
    next(&mut v, &wizard);
    assert_eq!(step(&mut v, &wizard), SetupStep::Driver);
    assert_eq!(message(&mut v, &wizard), "드라이버 선택 필요");
}

/// The guidance names the debugger pack templates the repository ships: each folder of
/// [`DEBUGGER_TEMPLATES`] holds a template of that pack id that implements [`DEBUGGER_TYPE`].
/// Catches a template renamed or given another id or type while the guidance still sends people
/// to the old one.
#[test]
fn the_guidance_names_the_shipped_debugger_templates() {
    let manifests = [
        (
            "rsp_debugger",
            include_str!("../../../../templates/rsp_debugger/pack.toml"),
        ),
        (
            "t32_debugger",
            include_str!("../../../../templates/t32_debugger/pack.toml"),
        ),
    ];
    assert_eq!(
        DEBUGGER_TEMPLATES.map(|t| t.0),
        manifests.map(|m| m.0),
        "the guidance and the templates name the same folders, in this order"
    );
    for ((folder, id, ..), (_, manifest)) in DEBUGGER_TEMPLATES.iter().zip(manifests) {
        assert!(manifest.contains(&format!("\nid = \"{id}\"\n")), "{folder}");
        assert!(
            manifest.contains(&format!("\nimplements = [\"{DEBUGGER_TYPE}\"]\n")),
            "{folder}"
        );
    }
}

/// The numbered segment must have room for its whole label in each window language.
#[gpui::test]
fn setup_step_labels_fit_at_ui14(cx: &mut TestAppContext) {
    let rig = rig(cx, "bench-wizard-labels");
    let (wizard, mut v) = open(cx, &rig);
    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
    let label_size = px(hbs_ui::metrics::UiMetrics::new(font, font).ui_font_size());
    for language in [UiLanguage::English, UiLanguage::Korean] {
        v.update(|_, cx| {
            let look = wizard.read(cx).look.clone();
            look.update(cx, |a, cx| {
                a.set_fonts(font, font, cx);
                a.set_language(language, cx);
            });
        });
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        for (i, step) in SetupStep::ALL.into_iter().enumerate() {
            let title = format!("{} {}", i + 1, step.title(language));
            let selector = format!("setup-step-{}-label", i + 1);
            let label = v
                .debug_bounds(Box::leak(selector.into_boxed_str()))
                .unwrap();
            let width = v.update(|w, _| {
                let run = gpui::TextRun {
                    len: title.len(),
                    font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                    ..Default::default()
                };
                w.text_system()
                    .shape_line(title.clone().into(), label_size, &[run], None)
                    .width
            });
            assert!(label.size.width + px(1.) >= width, "{title}");
        }
    }
}

/// Review I9 (ACC-7.25): the refusal of a step stays after the window's language changes and is
/// drawn in the new language, the old words gone. Catches the wizard keeping its status as a
/// string of the event's language again, and a language observer that writes over it.
#[gpui::test]
fn a_refused_step_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let rig = rig(cx, "bench-wizard-language");
    let (wizard, mut v) = open(cx, &rig);
    v.run_until_parked();
    type_in(&mut v, &wizard, SetupField::Type, "demo.pump@1");
    next(&mut v, &wizard);
    let reason = |lang| {
        refused(
            lang,
            SetupField::Type,
            lang.label(
                "No type the registry declares",
                "레지스트리가 선언한 타입이 아님",
            ),
        )
    };
    let (korean, english) = (reason(UiLanguage::Korean), reason(UiLanguage::English));
    assert_eq!(
        korean,
        "장비 타입 · 쓸 수 없음(레지스트리가 선언한 타입이 아님)"
    );
    assert_eq!(message(&mut v, &wizard), korean);
    v.update(|_, cx| {
        let look = wizard.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(UiLanguage::English, cx));
    });
    v.run_until_parked();
    assert_eq!(message(&mut v, &wizard), english);
    v.update(|w, cx| w.draw(cx).clear(cx));
    let painted = |v: &mut VisualTestContext, text: &str| {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        v.debug_bounds(selector).is_some()
    };
    assert!(painted(&mut v, &english), "{english}");
    assert!(!painted(&mut v, &korean), "{korean}");
}
