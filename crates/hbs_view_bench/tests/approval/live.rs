use super::*;
use hbs_station::{BenchRequest, EnginePlace, SessionState, StationEvent};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

fn copy_folder(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap_or_else(|e| panic!("{e:?}"));
    for e in fs::read_dir(src).unwrap_or_else(|e| panic!("{e:?}")) {
        let e = e.unwrap_or_else(|e| panic!("{e:?}"));
        let to = dst.join(e.file_name());
        if e.file_type().unwrap_or_else(|e| panic!("{e:?}")).is_dir() {
            copy_folder(&e.path(), &to)
        } else {
            fs::copy(e.path(), to).unwrap_or_else(|e| panic!("{e:?}"));
        }
    }
}

struct Scenario {
    scratch: PathBuf,
    engine: EnginePlace,
    files: hbs_station::BenchFiles,
    peer: hbs_testkit::LoopbackPeer,
}

fn scenario() -> Scenario {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| panic!("crate outside workspace"));
    let scratch = hbs_testkit::scratch_dir("approval-live");
    let install = scratch.join("install");
    copy_folder(&repo.join("packs"), &install.join("packs"));
    let test_exe = std::env::current_exe().unwrap_or_else(|e| panic!("{e:?}"));
    let built = test_exe
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| panic!("missing build directory"));
    let engine = install.join("hbs.exe");
    fs::copy(built.join("examples/approval_session.exe"), &engine)
        .unwrap_or_else(|e| panic!("{e:?}"));
    fs::copy(
        built.join("hbs-driver-std.exe"),
        install.join("hbs-driver-std.exe"),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let project = scratch.join("project");
    let sample = repo.join("fixtures/s4/protected_supply");
    let pack = project.join(".hbstudio/packs/example.protected");
    fs::create_dir_all(&pack).unwrap_or_else(|e| panic!("{e:?}"));
    for f in ["pack.toml", "supply.driver.toml"] {
        fs::copy(sample.join(f), pack.join(f)).unwrap_or_else(|e| panic!("{e:?}"));
    }
    fs::write(
        project.join("hbstudio.toml"),
        "schema=1\n[pack]\n\"example.protected\"='=0.1.0'\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    fs::create_dir(project.join("duts")).unwrap_or_else(|e| panic!("{e:?}"));
    let base = project.join("duts/parent.dut.toml");
    let child = project.join("duts/rig_a.dut.toml");
    let parent=fs::read_to_string(sample.join("rig.dut.toml")).unwrap_or_else(|e| panic!("{e:?}")).replace("name = \"rig_a\"","name = \"parent\"\npause_limit = \"20 s\"\nidle_limit = \"40 s\"\nsafe_order = [\"main\"]");
    fs::write(&base, parent + "\n[image]\napp='app.elf'\n").unwrap_or_else(|e| panic!("{e:?}"));
    fs::copy(
        repo.join("fixtures/s2/example/build/ecu_a/app.elf"),
        project.join("duts/app.elf"),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    fs::write(
        &child,
        "schema=1\nname='rig_a'\nextends='parent'\n[var]\ntitle='EXAMPLE'\n",
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let turns = vec![
        ("ID?\n", "DEMO,EXAMPLE0001\n"),
        ("HEALTH?\n", "READY\n"),
        ("PROT?\n", "30 5\n"),
        ("OVP 16\n", ""),
        ("PROT?\n", "16 5\n"),
        ("PROT?\n", "16 5\n"),
        ("OCP 3\n", ""),
        ("PROT?\n", "16 3\n"),
        ("WATCH?\n", "disarmed 0\n"),
        ("ARM 2\n", ""),
        ("WATCH?\n", "armed 2\n"),
        ("OFF\n", ""),
        ("OUT?\n", "OFF\n"),
    ];
    let peer = hbs_testkit::loopback_lines(
        turns,
        "KICK\n",
        &scratch.join("device.bytes"),
        Duration::from_secs(45),
    );
    let bench = project.join("example.bench.toml");
    fs::write(&bench,format!("schema=1\nname='example'\n[device.psu]\ndriver='example.protected'\naddress='tcp:127.0.0.1:{}'\nexpect={{serial='EXAMPLE0001'}}\n[wiring]\nmain='psu.ep1.1'\n",peer.port())).unwrap_or_else(|e| panic!("{e:?}"));
    let (bench, chain) =
        hbs_workspace::saved_bench_files(&bench, &child).unwrap_or_else(|e| panic!("{e:?}"));
    let pins = chain
        .iter()
        .map(|f| (f.path.as_ref(), f.digest.hex()))
        .collect::<Vec<_>>();
    let files = Station::bench_files((&bench.path, bench.digest.hex()), &pins)
        .unwrap_or_else(|e| panic!("bench file pins: {e:?}"));
    Scenario {
        scratch,
        engine: EnginePlace::new(Arc::<Path>::from(engine))
            .unwrap_or_else(|| panic!("invalid engine path")),
        files,
        peer,
    }
}

fn painted(
    cx: &mut TestAppContext,
    station: &Entity<Station>,
    purpose: ApprovalPurpose,
) -> (
    VisualTestContext,
    Entity<ApprovalDialog>,
    Vec<(String, String)>,
) {
    let w = cx.open_window(size(px(850.), px(680.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        let dialog = ApprovalDialog::open(station.clone(), purpose, look.clone(), w, cx)
            .unwrap_or_else(|e| panic!("{e:?}"));
        let modal = cx.new(|cx| {
            Modal::new(
                ApprovalDialog::spec(purpose).unwrap_or_else(|e| panic!("{e:?}")),
                look,
                w,
                cx,
            )
            .with_content(dialog.clone())
        });
        Host { dialog, modal }
    });
    let root = w.root(cx).unwrap_or_else(|e| panic!("{e:?}"));
    let mut v = VisualTestContext::from_window(w.into(), cx);
    v.run_until_parked();
    let dialog = v.update(|_, cx| root.read(cx).dialog.clone());
    let count = v.update(|_, cx| {
        dialog
            .read(cx)
            .rows
            .as_ref()
            .unwrap_or_else(|| panic!("missing approval rows"))
            .items
            .len()
    });
    let mut items = Vec::new();
    for i in 0..count {
        v.update(|window, cx| {
            let tree = dialog.read(cx).tree.clone();
            tree.update(cx, |tree, cx| tree.select(&i.to_string(), cx))
                .unwrap_or_else(|e| panic!("{e:?}"));
            window.draw(cx).clear(cx);
            let frame = dialog.read(cx).frame(cx);
            let row = frame
                .rows
                .into_iter()
                .find(|r| r.index == i)
                .unwrap_or_else(|| panic!("selected row {i} was not painted"));
            items.push((
                row.label
                    .unwrap_or_else(|| panic!("missing painted label"))
                    .to_string(),
                row.detail
                    .unwrap_or_else(|| panic!("missing painted detail"))
                    .to_string(),
            ));
        });
    }
    (v, dialog, items)
}

fn includes(rows: &[(String, String)], label: &str, detail: &[&str]) {
    assert!(rows.iter().any(|(title,value)|title.contains(label)&&detail.iter().all(|s|value.contains(s))),"missing {label} {detail:?} in {rows:#?}");
}

#[gpui::test]
async fn product_engine_evidence_is_painted_before_and_after_protection_readback(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "approval::tests::live::product_engine_evidence_is_painted_before_and_after_protection_readback",
        hbs_testkit::Limits {
            case: Duration::from_secs(75),
            reap: Duration::from_secs(10),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let Scenario {
        scratch,
        engine,
        files,
        peer,
    } = scenario();
    cx.executor().allow_parking();
    let station = cx.new(|cx| Station::new(Some(engine), cx));
    // Await model publications, including faults and child exit, on the foreground test executor.
    let _events = cx.update(|cx| {
        cx.subscribe(&station, |entity, event: &StationEvent, cx| {
            if matches!(event, StationEvent::Changed(_)) {
                cx.notify(entity.entity_id());
            }
        })
    });
    station.update(cx, |s, cx| s.start_session(cx)).unwrap();
    cx.condition(&station, |s, _| {
        let state = &s.snapshot().session;
        assert!(
            !matches!(
                state,
                SessionState::ControlEnded(_) | SessionState::Ended(_)
            ),
            "{state:?}"
        );
        *state == SessionState::Ready
    })
    .await;
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files), cx)
        })
        .unwrap();
    cx.condition(&station, |s, _| {
        let snap = s.snapshot();
        assert!(snap.bench.error.is_none(), "{:?}", snap.bench.error);
        snap.bench.pending.is_none() && snap.bench.connection.is_some()
    })
    .await;
    let (mut view, dialog, pre) = painted(cx, &station, ApprovalPurpose::Arm);
    for (label, values) in [
        ("벤치", vec!["example"]),
        ("DUT 프로필", vec!["rig_a"]),
        ("DUT 값", vec!["DUT parent", "rail.vbat.max", "16 V"]),
        ("DUT 값", vec!["DUT rig_a", "var.title", "EXAMPLE"]),
        ("이미지", vec!["DUT parent", "app.elf", "aa3fc0bc"]),
        ("장비 신원", vec!["EXAMPLE0001", "응답 확인"]),
        ("팩 판", vec!["0.1.0"]),
        ("어댑터 판", vec![env!("CARGO_PKG_VERSION")]),
        ("능력 그룹", vec!["protection", "watchdog"]),
        ("능력별 검증", vec!["선언됨"]),
        ("Job 소속", vec!["Job 안"]),
        ("Job 닫기 종료", vec!["닫힐 때 종료"]),
        ("Job 이탈", vec!["분리 불가"]),
        ("팩 상태", vec!["허용 기록"]),
        ("열기 효과", vec!["bytes"]),
        ("실제 안전 순서", vec!["main"]),
        ("유휴 한계", vec!["40000000000 ns"]),
        ("일시 정지 한계", vec!["20000000000 ns"]),
        ("보호 요청", vec!["16 V"]),
        ("보호 요청", vec!["3 A"]),
        ("보호 되읽기", vec!["protection_state"]),
        ("안전 계획 저장", vec!["true"]),
        ("최악의 안전화 시간", vec![" ms"]),
        ("안전 목표", vec!["off"]),
        ("안전 확인 기한", vec![" ms"]),
        ("psu · ep1 · 1", vec!["main", "알 수 없음"]),
    ] {
        includes(&pre, label, &values);
    }
    toggle(&mut view, &dialog, Exception::Safety, "psu");
    view.update(|_, cx| dialog.update(cx, |d, cx| d.answer(1, cx)).unwrap());
    cx.condition(&station, |s, _| {
        let snap = s.snapshot();
        assert!(snap.bench.error.is_none(), "{:?}", snap.bench.error);
        snap.bench.pending.is_none()
    })
    .await;
    let (_, _, post) = painted(cx, &station, ApprovalPurpose::Permit);
    includes(&post, "protection_state", &["16 V", "설정값 되읽기"]);
    includes(&post, "protection_state", &["3 A", "설정값 되읽기"]);
    includes(&post, "watchdog_state", &["armed", "설정값 되읽기"]);
    station
        .update(cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
        .unwrap();
    cx.condition(&station, |s, _| {
        let snap = s.snapshot();
        assert!(snap.bench.error.is_none(), "{:?}", snap.bench.error);
        snap.bench.connection.is_none()
    })
    .await;
    station.update(cx, |s, cx| s.end_session(cx)).unwrap();
    cx.condition(&station, |s, _| {
        matches!(s.snapshot().session, SessionState::Ended(_))
    })
    .await;
    peer.finish();
    let bytes = fs::read_to_string(scratch.join("device.bytes")).unwrap();
    assert!(bytes.lines().any(|line| line == "KICK"), "{bytes}");
    assert!(
        bytes
            .lines()
            .filter(|line| *line != "KICK")
            .collect::<Vec<_>>()
            .ends_with(&["ARM 2", "WATCH?", "OFF", "OUT?"]),
        "{bytes}"
    );
}
