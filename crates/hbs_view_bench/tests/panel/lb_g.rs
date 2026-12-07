//! Package LB-G (ADR 0057; `hbs_view_bench.md` "P2-C"): the bench panel's device rows say the
//! layer of each value (` · 벤치 파일` / ` · 벤치 로컬 층`) and warn without an address, and the
//! bench page's 「이 PC」 section shows and writes this PC's local layer. The bench files are
//! the hand layers of `fixtures/s11/bench_layers/` in scratch folders; no port is opened.
use super::*;
use hbs_station::{BenchEvidence, EvidenceAbsence, EvidenceKind, EvidenceSource, EvidenceValue};
use hbs_ui::tree::TreeSource;
use std::{collections::HashSet, fs, path::PathBuf};

const SHARED: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.toml");
const LOCAL: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.local.toml");
const REFUSED_DRIVER: &str =
    include_str!("../../../../fixtures/s11/bench_layers/refused/driver/desk3.bench.local.toml");

/// A scratch folder with the hand shared layer and, when given, a local layer beside it; the
/// shared layer's path.
fn bench(prefix: &str, local: Option<&str>) -> PathBuf {
    let folder = hbs_testkit::scratch_dir(prefix);
    let bench = folder.join("desk3.bench.toml");
    fs::write(&bench, SHARED).unwrap_or_else(|e| panic!("{e}"));
    if let Some(local) = local {
        fs::write(folder.join("desk3.bench.local.toml"), local).unwrap_or_else(|e| panic!("{e}"));
    }
    bench
}

/// The panel's declared rows of the saved bench at `path`, each as its label, detail, icon and
/// tooltip lines.
fn declared(path: &std::path::Path) -> Vec<(String, String, Option<Icon>, Vec<String>)> {
    let mut rows = Rows::prepare(hbs_ui::UiLanguage::Korean, None, &HashSet::new());
    rows.add_declaration(&hbs_workspace::saved_bench_declaration(path), None);
    (0..rows.len())
        .filter_map(|i| {
            let row = rows.row(i)?;
            let tip = rows
                .row_tooltip(i)
                .map(|tip| tip.lines().map(str::to_owned).collect())
                .unwrap_or_default();
            Some((
                row.label.to_string(),
                row.detail.map(|d| d.to_string()).unwrap_or_default(),
                row.icon,
                tip,
            ))
        })
        .collect()
}

fn device<'r>(
    rows: &'r [(String, String, Option<Icon>, Vec<String>)],
    name: &str,
) -> &'r (String, String, Option<Icon>, Vec<String>) {
    rows.iter()
        .find(|(label, ..)| label == name)
        .unwrap_or_else(|| panic!("no row {name}: {rows:?}"))
}

/// The declared device rows of the hand layers: each tooltip line of an address, an identity, a
/// unit and settings ends with the layer that wrote the value, by hand against
/// `layered.cases`; a device neither layer gives an address warns with `쓸 수 없음(주소 없음)` in
/// its row and its tooltip; without the local layer every value is the bench file's; a local
/// layer that cannot be used is shown with its cause in place of the devices. Catches a local
/// value said to be the bench file's (or the other way round), the layer word missing, an
/// address made up for a device without one or its row drawn as a usable device, and a broken
/// local layer's values shown as the bench file's.
#[test]
fn declared_rows_say_the_layer_of_each_value_and_warn_without_an_address() {
    let layered = declared(&bench("lbg-panel-layered", Some(LOCAL)));
    let (_, psu_detail, psu_icon, psu) = device(&layered, "psu1");
    assert_eq!(*psu_icon, Some(Icon::Device));
    assert!(!psu_detail.contains("주소 없음"), "{psu_detail}");
    assert_eq!(
        psu[..3],
        [
            "드라이버 · rigol.dp800",
            "주소 · tcp:192.0.2.10:5555 · 벤치 로컬 층",
            "기대 신원 · model=DP832, serial=EXAMPLE0101 · 벤치 로컬 층",
        ]
    );
    let (_, _, _, relay) = device(&layered, "relay1");
    assert_eq!(
        relay[1..4],
        [
            "주소 · serial:usb=FFFF:0001:EXAMPLE0001 · 벤치 로컬 층",
            "기대 신원 · 선언 없음",
            "설정 · baud, dtr, rts · 벤치 로컬 층",
        ]
    );
    let (_, _, _, t32) = device(&layered, "t32");
    assert_eq!(t32[1], "주소 · tcp:localhost:20000 · 벤치 파일");
    let (_, con_detail, con_icon, con) = device(&layered, "con1");
    assert_eq!(*con_icon, Some(Icon::Warning));
    assert!(
        con_detail.ends_with("쓸 수 없음(주소 없음)"),
        "{con_detail}"
    );
    assert_eq!(con[1], "주소 · 쓸 수 없음(주소 없음)");
    // Without this PC's layer: the bench file's values, and psu1 has no address.
    let shared = declared(&bench("lbg-panel-shared", None));
    let (_, psu_detail, psu_icon, psu) = device(&shared, "psu1");
    assert_eq!(*psu_icon, Some(Icon::Warning));
    assert!(
        psu_detail.ends_with("쓸 수 없음(주소 없음)"),
        "{psu_detail}"
    );
    assert_eq!(
        psu[1..3],
        [
            "주소 · 쓸 수 없음(주소 없음)",
            "기대 신원 · model=DP832 · 벤치 파일"
        ]
    );
    let (_, _, _, relay) = device(&shared, "relay1");
    assert_eq!(relay[3], "설정 · baud, dtr, rts · 벤치 파일");
    // A local layer the decoder refuses: its cause, no device.
    let broken = declared(&bench("lbg-panel-broken", Some(REFUSED_DRIVER)));
    assert_eq!(broken.len(), 1, "{broken:?}");
    let (label, detail, icon, _) = &broken[0];
    assert_eq!(label, "벤치 파일");
    assert_eq!(*icon, Some(Icon::Warning));
    assert!(
        detail.starts_with("벤치 로컬 층 · ") && detail.contains("local-key-not-allowed"),
        "{detail}"
    );
}

/// One bench value the engine names for a device (`hbs_wire.md` "P2-C").
fn named(
    kind: EvidenceKind,
    source: EvidenceSource,
    name: Option<&str>,
    requested: Option<&str>,
) -> BenchEvidence {
    BenchEvidence {
        kind: Known::Known(kind),
        source: Known::Known(source),
        subject: hbs_station::EvidenceSubject {
            name: name.map(str::to_owned),
            ..Default::default()
        },
        unavailable: None,
        requested: requested.map(|v| EvidenceValue::Text(v.into())),
        observed: None,
        origin: None,
        clock: None,
        detail: None,
    }
}

/// The device rows of an observation: the tooltip says the address and each identity clue with
/// the layer the engine names (its evidence's source, which wins over the app's own read), and a
/// device the engine names `no_address` warns with `쓸 수 없음(주소 없음)` in its row and
/// tooltip; that warned row is among the rows an AI operation's preflight problems read. Catches
/// the layer taken from anything but the engine's source, an address shown for a device without
/// one, and a device without an address drawn as information.
#[test]
fn observed_device_rows_say_the_engines_layer_and_warn_without_an_address() {
    use EvidenceKind::{Address, IdentityField};
    use EvidenceSource::{BenchFile, BenchLocal};
    let device = |name: &str, evidence| BenchDevice {
        device: name.into(),
        connection: name.into(),
        state: Known::Known(DevicePhase::Disconnected),
        identity: Known::Known(DeviceIdentity::Undeclared),
        unreadable_protection: None,
        unverified_safety: None,
        evidence,
    };
    let mut no_address = named(Address, BenchFile, None, None);
    no_address.unavailable = Some(Known::Known(EvidenceAbsence::NoAddress));
    let observation = BenchObservation {
        idle_time: None,
        session: 3,
        revision: None,
        closed: false,
        state: Known::Known(BenchPhase::Disarmed),
        fingerprint: None,
        devices: vec![
            device(
                "psu1",
                vec![
                    named(Address, BenchLocal, None, Some("tcp:192.0.2.10:5555")),
                    named(
                        IdentityField,
                        BenchLocal,
                        Some("serial"),
                        Some("EXAMPLE0101"),
                    ),
                ],
            ),
            device(
                "t32",
                vec![
                    named(Address, BenchFile, None, Some("tcp:localhost:20000")),
                    named(
                        IdentityField,
                        BenchFile,
                        Some("model"),
                        Some("EXAMPLE-MODEL"),
                    ),
                ],
            ),
            device("con1", vec![no_address]),
        ],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    };
    let lang = hbs_ui::UiLanguage::Korean;
    let rows = Rows::prepare(lang, Some(&observation), &HashSet::new());
    let tip = |name: &str| {
        let index = (0..rows.len())
            .find(|&i| {
                rows.row(i)
                    .is_some_and(|r| r.label.as_ref() == name && r.depth == 1)
            })
            .unwrap_or_else(|| panic!("no row {name}"));
        (
            rows.row(index),
            rows.row_tooltip(index).map(|t| t.to_string()),
        )
    };
    let (psu, psu_tip) = tip("psu1");
    assert_eq!(
        psu_tip.as_deref(),
        Some(
            "주소 · tcp:192.0.2.10:5555 · 벤치 로컬 층\n기대 신원 · serial=EXAMPLE0101 · 벤치 로컬 층"
        )
    );
    assert_eq!(psu.and_then(|r| r.icon), Some(Icon::Info));
    let (_, t32_tip) = tip("t32");
    assert_eq!(
        t32_tip.as_deref(),
        Some("주소 · tcp:localhost:20000 · 벤치 파일\n기대 신원 · model=EXAMPLE-MODEL · 벤치 파일")
    );
    let (con, con_tip) = tip("con1");
    assert_eq!(con_tip.as_deref(), Some("주소 · 쓸 수 없음(주소 없음)"));
    let con = con.unwrap_or_else(|| panic!("con1"));
    assert_eq!(con.icon, Some(Icon::Warning));
    assert!(
        con.detail
            .as_deref()
            .is_some_and(|d| d.ends_with(" · 쓸 수 없음(주소 없음)")),
        "{con:?}"
    );
    let warned: Vec<_> = observed_rows(lang, &observation)
        .into_iter()
        .filter(|r| r.icon == Icon::Warning)
        .map(|r| r.subject)
        .collect();
    assert_eq!(warned, ["con1"]);
}

/// The bench page of `bench` in a window, with the demo pack's product place (the page's form
/// needs a ready registry); the documents, the station and the editor.
fn page(
    cx: &mut TestAppContext,
    root: &std::path::Path,
    bench: &std::path::Path,
) -> (
    VisualTestContext,
    Entity<BenchEditor>,
    Entity<Documents>,
    Entity<Station>,
) {
    let pack = root.join("product/demo");
    for (path, bytes) in [
        (
            "pack.toml",
            &include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml")[..],
        ),
        (
            "types/fan.type.toml",
            &include_bytes!(
                "../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"
            )[..],
        ),
        (
            "commands/fan.hbt",
            &include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt")[..],
        ),
        (
            "fan.driver.toml",
            &include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml")[..],
        ),
    ] {
        let file = pack.join(path);
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{e}"));
        }
        fs::write(file, bytes).unwrap_or_else(|e| panic!("{e}"));
    }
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
    docs.update(cx, |d, cx| d.open(bench, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let station = cx.new(|cx| Station::new(None, cx));
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let window = cx.open_window(size(px(900.), px(700.)), |window, cx| {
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
    let editor = window.root(cx).unwrap_or_else(|e| panic!("{e}"));
    let visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    (visual, editor, docs, station)
}

/// The page's painted rows as `<label>|<detail>`.
fn painted(visual: &mut VisualTestContext, editor: &Entity<BenchEditor>) -> Vec<String> {
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        editor
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|r| {
                format!(
                    "{}|{}",
                    r.label.as_deref().unwrap_or_default(),
                    r.detail.as_deref().unwrap_or_default()
                )
            })
            .collect()
    })
}

/// The section's row of `device`'s `key`.
fn local_row(
    visual: &mut VisualTestContext,
    editor: &Entity<BenchEditor>,
    device: &str,
    key: hbs_workspace::LocalKey,
) -> usize {
    visual.update(|_, cx| {
        editor
            .read(cx)
            .local_section()
            .and_then(|s| {
                s.rows
                    .iter()
                    .position(|r| r.device.as_str() == device && r.key == key)
            })
            .unwrap_or_else(|| panic!("no section row {device} {key:?}"))
    })
}

/// The bench page's 「이 PC」 section: its head says the values are this PC's and not
/// committed; each key of each device says the value both layers make and its layer; a value
/// confirmed in the section makes the local layer beside the bench (the shared file untouched),
/// says it was saved, reads the section again and tells the assembly; while the safety fields
/// are read-only, or while the local layer's own document has unsaved edits, nothing is
/// written; a local layer that cannot be used is shown with its cause, offers no row and is
/// left as it is. Catches a write to the bench file, a write while armed or over unsaved edits,
/// a section that does not show the new value or its layer, an edit offered on a broken layer,
/// and a broken layer written over.
#[gpui::test]
fn the_this_pc_section_writes_the_local_layer_beside_the_bench(cx: &mut TestAppContext) {
    use hbs_workspace::LocalKey;
    let root = hbs_testkit::scratch_dir("lbg-this-pc");
    let bench = root.join("desk3.bench.toml");
    let shared = "schema = 2\nname = \"desk3\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n";
    fs::write(&bench, shared).unwrap_or_else(|e| panic!("{e}"));
    let beside = root.join("desk3.bench.local.toml");
    let (mut visual, editor, docs, station) = page(cx, &root, &bench);
    let rows = painted(&mut visual, &editor);
    assert!(
        rows.contains(&"이 PC|이 PC만의 값 · 커밋하지 않음(*.bench.local.toml)".to_owned()),
        "{rows:?}"
    );
    for row in [
        "fan · 주소|쓸 수 없음(주소 없음)",
        "fan · unit|설정 안 함",
        "fan · 기대 신원|설정 안 함",
        "fan · 설정|설정 안 함",
    ] {
        assert!(rows.contains(&row.to_owned()), "{row}: {rows:?}");
    }
    let written = Rc::new(std::cell::Cell::new(0));
    let count = written.clone();
    let _watch = visual.update(|_, cx| {
        cx.subscribe(&editor, move |_, event: &BenchEditorEvent, _| {
            if matches!(event, BenchEditorEvent::LocalLayerWritten) {
                count.set(count.get() + 1);
            }
        })
    });
    let address = local_row(&mut visual, &editor, "fan", LocalKey::Address);
    // Armed: the safety fields are read-only, and so is this PC's layer.
    #[cfg(feature = "fixtures")]
    {
        let normal = visual.update(|_, cx| (*station.read(cx).snapshot()).clone());
        visual.update(|w, cx| {
            let mut armed = normal.clone();
            armed.bench.connection = Some(7);
            armed.bench.observation = Some(Arc::new(BenchObservation {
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
            station.update(cx, |s, cx| hbs_station::fixtures::publish(s, armed, cx));
            editor.update(cx, |e, cx| {
                e.select_local(address, w, cx);
                e.apply_local("tcp:127.0.0.1:5025".into(), cx);
            });
        });
        visual.run_until_parked();
        visual.update(|_, cx| {
            assert_eq!(
                editor.read(cx).local_message(cx).map(|m| m.to_string()),
                Some("쓸 수 없음(안전 항목 읽기 전용)".into())
            );
        });
        assert!(!beside.exists());
        visual.update(|_, cx| {
            station.update(cx, |s, cx| hbs_station::fixtures::publish(s, normal, cx))
        });
    }
    visual.update(|w, cx| {
        editor.update(cx, |e, cx| {
            e.select_local(address, w, cx);
            assert_eq!(e.local_selected(), Some(address));
            assert_eq!(e.selected(), None);
            e.apply_local("tcp:127.0.0.1:5025".into(), cx);
        })
    });
    visual.run_until_parked();
    assert_eq!(
        fs::read_to_string(&beside).unwrap_or_default(),
        "schema = 1\nbench = \"desk3\"\n\n[device.fan]\naddress = \"tcp:127.0.0.1:5025\"\n"
    );
    assert_eq!(fs::read_to_string(&bench).unwrap_or_default(), shared);
    assert_eq!(written.get(), 1);
    visual.update(|_, cx| {
        assert_eq!(
            editor.read(cx).local_message(cx).map(|m| m.to_string()),
            Some("벤치 로컬 층 · 저장됨".into())
        );
    });
    let rows = painted(&mut visual, &editor);
    assert!(
        rows.contains(&"fan · 주소|tcp:127.0.0.1:5025 · 벤치 로컬 층".to_owned()),
        "{rows:?}"
    );
    // The local layer open with unsaved edits: the section writes nothing over them.
    docs.update(&mut visual, |d, cx| d.open(&beside, cx))
        .unwrap_or_else(|e| panic!("{e:?}"));
    visual.run_until_parked();
    let local_id = visual.update(|_, cx| {
        let d = docs.read(cx);
        d.ids()
            .into_iter()
            .find(|id| {
                d.snapshot(*id)
                    .is_some_and(|s| s.path.file_name() == beside.file_name())
            })
            .unwrap_or_else(|| panic!("the local layer's document"))
    });
    visual.update(|w, cx| {
        // An edit of the open document: its first line moved down.
        docs.update(cx, |d, cx| {
            let base = d.snapshot(local_id).map(|s| s.revision);
            d.move_lines(
                local_id,
                base.unwrap_or_else(|| panic!("revision")),
                0..1,
                1,
                cx,
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
            assert!(d.snapshot(local_id).is_some_and(|s| s.dirty));
        });
        let unit = editor
            .read(cx)
            .local_section()
            .and_then(|s| {
                s.rows
                    .iter()
                    .position(|r| r.device.as_str() == "fan" && r.key == LocalKey::Unit)
            })
            .unwrap_or_else(|| panic!("unit row"));
        editor.update(cx, |e, cx| {
            e.select_local(unit, w, cx);
            e.apply_local("2".into(), cx);
        });
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(
            editor.read(cx).local_message(cx).map(|m| m.to_string()),
            Some("쓸 수 없음(저장 안 됨 · 벤치 로컬 층)".into())
        );
    });
    assert_eq!(written.get(), 1);
    assert!(
        !fs::read_to_string(&beside)
            .unwrap_or_default()
            .contains("unit")
    );
}

/// A local layer that cannot be used: the section shows its cause and offers no row, and
/// nothing is written to it. Catches a broken layer read as absent (the bench file's values with
/// an offer to edit) and a write over it.
#[gpui::test]
fn a_broken_local_layer_is_shown_on_the_page_and_left_as_it_is(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("lbg-this-pc-broken");
    let bench = root.join("desk3.bench.toml");
    fs::write(
        &bench,
        "schema = 2\nname = \"desk3\"\n\n[device.psu1]\ndriver = \"demo.fan_ascii\"\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let beside = root.join("desk3.bench.local.toml");
    fs::write(&beside, REFUSED_DRIVER).unwrap_or_else(|e| panic!("{e}"));
    let (mut visual, editor, _docs, _station) = page(cx, &root, &bench);
    let rows = painted(&mut visual, &editor);
    let broken = rows
        .iter()
        .find(|r| r.starts_with("벤치 로컬 층|"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert!(
        broken.starts_with("벤치 로컬 층|쓸 수 없음(벤치 로컬 층 · ")
            && broken.contains("local-key-not-allowed"),
        "{broken}"
    );
    assert!(
        !rows.iter().any(|r| r.starts_with("psu1 · 주소|")),
        "{rows:?}"
    );
    visual.update(|w, cx| {
        editor.update(cx, |e, cx| {
            assert!(e.local_section().is_some_and(|s| !s.editable()));
            e.select_local(0, w, cx);
            assert_eq!(e.local_selected(), None);
            e.apply_local("tcp:127.0.0.1:5025".into(), cx);
        })
    });
    visual.run_until_parked();
    assert_eq!(
        fs::read_to_string(&beside).unwrap_or_default(),
        REFUSED_DRIVER
    );
}

/// Review I9 (ACC-7.25): what the bench page said after a press of [Undo] that cannot act, and
/// what its 「이 PC」 section said after a value that changes nothing, stay after the window's
/// language changes and are drawn in the new language, the old words gone. Catches the editor
/// storing either message as a string of the event's language again, and the language
/// observer's read of the form clearing the page's message.
#[gpui::test]
fn the_page_keeps_what_it_said_across_a_change_of_language(cx: &mut TestAppContext) {
    use hbs_workspace::LocalKey;
    let root = hbs_testkit::scratch_dir("lbg-said-language");
    let bench = root.join("desk3.bench.toml");
    let shared = "schema = 2\nname = \"desk3\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n";
    fs::write(&bench, shared).unwrap_or_else(|e| panic!("{e}"));
    let (mut visual, editor, _docs, _station) = page(cx, &root, &bench);
    visual.update(|w, cx| w.draw(cx).clear(cx));
    let undo = visual
        .debug_bounds("bench-undo-label")
        .unwrap_or_else(|| panic!("no undo button"));
    visual.simulate_click(undo.center(), gpui::Modifiers::none());
    visual.run_until_parked();
    let address = local_row(&mut visual, &editor, "fan", LocalKey::Address);
    visual.update(|w, cx| {
        editor.update(cx, |e, cx| {
            e.select_local(address, w, cx);
            e.apply_local(String::new(), cx);
        })
    });
    visual.run_until_parked();
    let said = |visual: &mut VisualTestContext| {
        visual.update(|_, cx| {
            let e = editor.read(cx);
            (
                e.message(cx).map(str::to_owned),
                e.local_message(cx).map(str::to_owned),
            )
        })
    };
    let korean = ["쓸 수 없음(되돌릴 편집 없음)", "바뀐 것 없음"];
    let english = ["Unavailable (nothing to undo)", "No change"];
    assert_eq!(
        said(&mut visual),
        (Some(korean[0].to_owned()), Some(korean[1].to_owned()))
    );
    visual.update(|_, cx| {
        let look = editor.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    visual.run_until_parked();
    assert_eq!(
        said(&mut visual),
        (Some(english[0].to_owned()), Some(english[1].to_owned()))
    );
    visual.update(|w, cx| w.draw(cx).clear(cx));
    for text in english {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        assert!(visual.debug_bounds(selector).is_some(), "{selector}");
    }
    for text in korean {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
        assert!(visual.debug_bounds(selector).is_none(), "{selector}");
    }
}

/// Package UXR-W3H (`ux.md` 2.3 「「이 PC」 구역의 주소」, goal 2): the address row of the 「이 PC」
/// section is a combo box whose candidates are the station's last discovery for the device's
/// driver, with the clues the system gave; a discovery of another driver offers nothing; the
/// field asks for no discovery itself; the address chosen is written as one typed. Catches the
/// address as a plain text field again, candidates of another driver, and a field that sends a
/// request of its own.
#[cfg(feature = "fixtures")]
#[gpui::test]
fn the_this_pc_address_offers_the_last_discovery_of_the_devices_driver(cx: &mut TestAppContext) {
    use hbs_station::{DiscoveryCandidate, DiscoveryHint, DiscoveryQuery};
    use hbs_workspace::LocalKey;
    let root = hbs_testkit::scratch_dir("lbg-this-pc-address");
    let bench = root.join("desk3.bench.toml");
    let shared = "schema = 2\nname = \"desk3\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n";
    fs::write(&bench, shared).unwrap_or_else(|e| panic!("{e}"));
    let beside = root.join("desk3.bench.local.toml");
    let (mut visual, editor, _docs, station) = page(cx, &root, &bench);
    let address = local_row(&mut visual, &editor, "fan", LocalKey::Address);
    let normal = visual.update(|_, cx| (*station.read(cx).snapshot()).clone());
    let found = |driver: &str| {
        let mut snapshot = normal.clone();
        snapshot.bench.discovery = Some(DiscoveryQuery {
            driver: driver.into(),
            transport: "serial".into(),
        });
        snapshot.bench.candidates = Some(Arc::from([DiscoveryCandidate {
            address: "serial:usb=FFFF:0001:EXAMPLE0001".into(),
            hint: DiscoveryHint {
                serial: Some("EXAMPLE0001".into()),
                ..Default::default()
            },
        }]));
        snapshot
    };
    // A discovery of another driver: nothing offered.
    visual.update(|w, cx| {
        station.update(cx, |s, cx| {
            hbs_station::fixtures::publish(s, found("other.driver"), cx)
        });
        editor.update(cx, |e, cx| e.select_local(address, w, cx));
    });
    visual.run_until_parked();
    assert!(visual.update(|_, cx| editor.read(cx).address_candidates().is_empty()));
    // The device's driver's discovery: its address with the system's clues.
    visual.update(|_, cx| {
        station.update(cx, |s, cx| {
            hbs_station::fixtures::publish(s, found("demo.fan_ascii"), cx)
        })
    });
    visual.run_until_parked();
    let offered = visual.update(|_, cx| editor.read(cx).address_candidates());
    assert_eq!(offered.len(), 1, "{offered:?}");
    assert_eq!(offered[0].0, "serial:usb=FFFF:0001:EXAMPLE0001");
    assert!(
        offered[0]
            .1
            .as_deref()
            .is_some_and(|d| d.contains("시리얼 EXAMPLE0001")),
        "{offered:?}"
    );
    // The chosen address is written as a typed one.
    visual.update(|_, cx| {
        editor.update(cx, |e, cx| {
            e.apply_local("serial:usb=FFFF:0001:EXAMPLE0001".into(), cx)
        })
    });
    visual.run_until_parked();
    assert_eq!(
        fs::read_to_string(&beside).unwrap_or_default(),
        "schema = 1\nbench = \"desk3\"\n\n[device.fan]\naddress = \"serial:usb=FFFF:0001:EXAMPLE0001\"\n"
    );
}

/// Package UXR-T2 (`ux.md` 2.3 「있는 벤치에 더하기」): the page draws no [장비 더하기…] until it is
/// told of the status bar's choices. Off, it says its reason when pressed and asks for nothing;
/// the choice beside it asks for its window alone, and a reason that no choice fixes has none.
/// On, a press asks for this page's document. What a press said of the old state goes with it,
/// and it is drawn in the window's language. Catches an off button that asks, an off button
/// without its choice, a choice offered for a reason it does not fix, and an old reason kept.
#[gpui::test]
fn the_page_asks_to_add_a_device_only_while_it_can(cx: &mut TestAppContext) {
    use crate::{AddDeviceRefusal, BenchEditorEvent, BenchPageChoice};
    use hbs_schema::language::LocalizedText;
    let root = hbs_testkit::scratch_dir("uxr-t2-page");
    let bench = root.join("desk3.bench.toml");
    let shared = "schema = 2\nname = \"desk3\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n";
    fs::write(&bench, shared).unwrap_or_else(|e| panic!("{e}"));
    let (mut visual, editor, _docs, _station) = page(cx, &root, &bench);
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = asked.clone();
    let _watch = visual.update(|_, cx| {
        cx.subscribe(&editor, move |_, event: &BenchEditorEvent, _| {
            sink.borrow_mut().push(format!("{event:?}"))
        })
    });
    const ADD: &str = "bench-page-add-device-label";
    const CHOOSE: &str = "bench-page-choose-label";
    let drawn = |visual: &mut VisualTestContext, selector: &'static str| {
        visual.update(|w, cx| w.draw(cx).clear(cx));
        visual.debug_bounds(selector)
    };
    let press = |visual: &mut VisualTestContext, selector: &'static str| {
        let place = drawn(visual, selector).unwrap_or_else(|| panic!("missing {selector}"));
        visual.simulate_click(place.center(), gpui::Modifiers::none());
        visual.run_until_parked();
    };
    let tell = |visual: &mut VisualTestContext, state: Result<(), AddDeviceRefusal>| {
        editor.update(visual, |e, cx| e.set_add_device(state, cx));
        visual.run_until_parked();
    };
    let said = |visual: &mut VisualTestContext| {
        visual.update(|_, cx| editor.read(cx).message(cx).map(str::to_owned))
    };
    let why = LocalizedText {
        english: "example reason".into(),
        korean: "예시 이유".into(),
    };
    assert_eq!(drawn(&mut visual, ADD), None);

    for (next, words) in [
        (BenchPageChoice::BenchFile, "벤치 파일 고르기…"),
        (BenchPageChoice::DutProfile, "DUT 프로필 고르기…"),
    ] {
        tell(
            &mut visual,
            Err(AddDeviceRefusal {
                why: why.clone(),
                next: Some(next),
            }),
        );
        press(&mut visual, ADD);
        assert!(asked.borrow().is_empty(), "{:?}", asked.borrow());
        assert_eq!(said(&mut visual).as_deref(), Some("쓸 수 없음(예시 이유)"));
        let selector: &'static str = Box::leak(hbs_ui::text_selector(words).into_boxed_str());
        assert!(drawn(&mut visual, selector).is_some(), "{words}");
        press(&mut visual, CHOOSE);
        assert_eq!(
            asked.borrow_mut().drain(..).collect::<Vec<_>>(),
            [format!("{:?}", BenchEditorEvent::Choose(next))]
        );
    }
    visual.update(|_, cx| {
        let look = editor.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx));
    });
    assert_eq!(
        said(&mut visual).as_deref(),
        Some("Unavailable (example reason)")
    );
    tell(&mut visual, Err(AddDeviceRefusal { why, next: None }));
    assert_eq!(said(&mut visual), None);
    assert!(drawn(&mut visual, ADD).is_some());
    assert_eq!(drawn(&mut visual, CHOOSE), None);

    tell(&mut visual, Ok(()));
    press(&mut visual, ADD);
    let document = visual.update(|_, cx| editor.read(cx).document());
    assert_eq!(
        asked.borrow().as_slice(),
        [format!("{:?}", BenchEditorEvent::AddDevice(document))]
    );
    assert_eq!(drawn(&mut visual, CHOOSE), None);
}
