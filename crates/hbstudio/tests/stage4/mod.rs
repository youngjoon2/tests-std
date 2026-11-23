use gpui::{AppContext, TestAppContext, VisualTestContext, px, size};
use hbs_station::{Station, fixtures::publish};
use hbs_ui::UiAppearance;
use hbs_view_dut::{DutServices, DutView};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};
use std::{fs, path::Path, sync::Arc};

#[gpui::test]
fn dut_editor_compares_saved_values_and_rechecks_bench_authority_at_edit_and_save(
    cx: &mut TestAppContext,
) {
    const LEAF: &str = include_str!("../../../../fixtures/s4/bench/leaf.dut.toml");
    const PARENT: &str = include_str!("../../../../fixtures/s4/bench/parent.dut.toml");
    let root = hbs_testkit::scratch_dir("dut-form");
    fs::create_dir(root.join("product")).unwrap();
    let leaf = root.join("leaf.dut.toml");
    let original = format!("{LEAF}\n[role.supply]\ntype = 'supply'\nfeeds = 'main'\n");
    fs::write(&leaf, &original).unwrap();
    fs::write(root.join("parent.dut.toml"), PARENT).unwrap();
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
    let station = cx.new(|cx| Station::new(None, cx));
    docs.update(cx, |d, cx| d.open(&leaf, cx)).unwrap();
    cx.run_until_parked();
    let id = docs.read_with(cx, |d, _| d.ids()[0]);
    let win = cx.open_window(size(px(830.), px(550.)), |w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        DutView::new(
            DutServices {
                documents: docs.clone(),
                registries: regs.clone(),
                station: station.clone(),
            },
            id,
            look,
            0,
            w,
            cx,
        )
    });
    let view = win.root(cx).unwrap();
    let mut v = VisualTestContext::from_window(win.into(), cx);
    v.run_until_parked();
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = view.read(cx).frame(cx);
        let index = |label: &str| {
            frame
                .rows
                .iter()
                .position(|r| r.label.as_deref() == Some(label))
                .unwrap_or_else(|| panic!("missing {label}: {frame:?}"))
        };
        assert!(
            frame.rows[index("rail.main.max")]
                .detail
                .as_deref()
                .unwrap()
                .contains("parent")
        );
        assert!(
            frame.rows[index("role.supply.feeds")]
                .detail
                .as_deref()
                .unwrap()
                .contains("main")
        );
        view.update(cx, |s, cx| {
            s.select(index("rail.main.max"), w, cx);
            s.apply("9 V", cx);
            s.select(index("limit.input.max"), w, cx);
            s.apply("12", cx);
            s.apply("12 A", cx);
            assert_eq!(
                docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
                original.as_bytes()
            );
            s.apply("4 V", cx);
        });
    });
    v.run_until_parked();
    let edited = original.replace("'5 V'", "'4 V'");
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        let frame = view.read(cx).frame(cx);
        let index = frame
            .rows
            .iter()
            .position(|r| r.label.as_deref() == Some("limit.input.max"))
            .unwrap();
        assert_eq!(
            frame.rows[index].detail.as_deref(),
            Some("저장된 값 5 V (현재 프로필) → 편집 중 4 V (현재 프로필)")
        );
        assert_eq!(fs::read(&leaf).unwrap(), original.as_bytes());
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            edited.as_bytes()
        );
        station.update(cx, |s, cx| {
            let mut snap = (*s.snapshot()).clone();
            snap.bench.connection = Some(4);
            snap.bench.observation = Some(Arc::new(hbs_station::BenchObservation {
                idle_time: None,
                session: 4,
                revision: Some(1),
                closed: false,
                state: hbs_station::Known::Known(hbs_station::BenchPhase::Armed),
                fingerprint: None,
                devices: vec![],
                channels: vec![],
                evidence: vec![],
                permit: None,
                detail: None,
            }));
            publish(s, snap, cx);
        });
        view.update(cx, |s, cx| {
            s.select(index, w, cx);
            s.apply("8 V", cx);
            assert!(s.save(cx).is_err());
        });
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            edited.as_bytes()
        );
        station.update(cx, |s, cx| {
            let mut snap = (*s.snapshot()).clone();
            snap.bench.connection = None;
            snap.bench.observation = None;
            publish(s, snap, cx);
        });
        view.update(cx, |s, cx| s.save(cx)).unwrap();
    });
    v.run_until_parked();
    assert_eq!(fs::read(&leaf).unwrap(), edited.as_bytes());
    assert_eq!(
        fs::read(root.join("parent.dut.toml")).unwrap(),
        PARENT.as_bytes()
    );
}

#[test]
fn the_welcome_project_refuses_an_existing_destination_without_changing_edited_files() {
    let root = hbs_testkit::scratch_dir("welcome-copy");
    let project = hbs_workspace::create_welcome_example(&root).unwrap();
    assert_eq!(project.root, root.join("hbstudio-example"));
    fs::write(&project.document, b"# edited by the user").unwrap();
    assert!(hbs_workspace::create_welcome_example(&root).is_err());
    assert_eq!(fs::read(project.document).unwrap(), b"# edited by the user");
    assert_eq!(fs::read_dir(project.root).unwrap().count(), 4);
}
