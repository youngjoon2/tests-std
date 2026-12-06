//! The DUT profile's field view: a row this file cannot change says why, the buttons that
//! cannot act are drawn disabled with their reason (FR-UXA-18), and a value written keeps the
//! rows and the chosen field (FR-UXA-42).

use gpui::{AppContext, Modifiers, TestAppContext, VisualTestContext, px, size};
use hbs_station::Station;
use hbs_ui::UiAppearance;
use hbs_view_dut::{DutServices, DutView};
use hbs_workspace::{Documents, PackPlaceInputs, Project, Registries, ScanLimits};
use std::{fs, path::Path, sync::Arc};

/// Catches an inherited row whose Enter does nothing, a button that cannot act drawn as one
/// that can, and a written value that empties the list and drops the chosen field. Before
/// FX-UI1b the inherited row was silent, the buttons were disabled with no reason, and each
/// value went through an empty list with the selection gone.
#[gpui::test]
fn the_dut_fields_say_why_and_keep_their_rows(cx: &mut TestAppContext) {
    const LEAF: &str = include_str!("../../../../fixtures/s4/bench/leaf.dut.toml");
    const PARENT: &str = include_str!("../../../../fixtures/s4/bench/parent.dut.toml");
    let root = hbs_testkit::scratch_dir("fx-ui1b-dut-fields");
    fs::create_dir(root.join("product")).unwrap();
    let leaf = root.join("leaf.dut.toml");
    fs::write(&leaf, LEAF).unwrap();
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
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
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
    v.update(|w, cx| w.draw(cx).clear(cx));
    // Nothing edited yet: undo, redo and save say why they cannot act.
    for selector in [
        "dut-undo-unavailable:쓸 수 없음(되돌릴 편집 없음)",
        "dut-redo-unavailable:쓸 수 없음(다시 할 편집 없음)",
        "dut-save-unavailable:쓸 수 없음(저장할 변경 없음)",
    ] {
        assert!(v.debug_bounds(selector).is_some(), "{selector}");
    }
    let Some(save) = v.debug_bounds("text:저장") else {
        panic!("no save button");
    };
    v.simulate_click(save.center(), Modifiers::none());
    v.run_until_parked();
    let limit = v.update(|w, cx| {
        assert_eq!(
            view.read(cx).message(cx).map(|m| m.to_string()).as_deref(),
            Some("쓸 수 없음(저장할 변경 없음)")
        );
        let frame = view.read(cx).frame(cx);
        let index = |label: &str| {
            frame
                .rows
                .iter()
                .position(|r| r.label.as_deref() == Some(label))
                .unwrap_or_else(|| panic!("missing {label}: {frame:?}"))
        };
        // A value of the parent profile is not this file's to change.
        view.update(cx, |s, cx| s.select(index("rail.main.max"), w, cx));
        assert_eq!(
            view.read(cx).message(cx).map(|m| m.to_string()).as_deref(),
            Some("쓸 수 없음(이 파일이 가진 값이 아님)")
        );
        let limit = index("limit.input.max");
        view.update(cx, |s, cx| {
            s.select(limit, w, cx);
            s.apply("4 V", cx);
        });
        // The rows stay while the new ones are made, and the field stays chosen.
        assert!(!view.read(cx).frame(cx).rows.is_empty());
        assert_eq!(view.read(cx).selected(), Some(limit));
        limit
    });
    v.run_until_parked();
    v.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(view.read(cx).selected(), Some(limit));
        assert_eq!(
            docs.read(cx).snapshot(id).unwrap().text.as_bytes(),
            LEAF.replace("'5 V'", "'4 V'").as_bytes()
        );
    });
    assert!(
        v.debug_bounds("dut-undo-unavailable:쓸 수 없음(되돌릴 편집 없음)")
            .is_none()
    );
    drop(v);
    fs::remove_dir_all(root).unwrap();
}

/// The texts the bench file's field view shows: its rows' labels and details and its message.
fn bench_texts(editor: &gpui::Entity<hbs_view_bench::BenchEditor>, cx: &gpui::App) -> Vec<String> {
    let view = editor.read(cx);
    let mut texts: Vec<String> = view
        .frame(cx)
        .rows
        .iter()
        .flat_map(|r| [r.label.clone(), r.detail.clone()])
        .flatten()
        .map(|t| t.to_string())
        .collect();
    texts.extend(view.message(cx).map(|m| m.to_string()));
    texts
}

/// Catches the bench file's field view left in the language it was built in, and its buttons
/// drawn as if they could act (FR-UXA-25, FR-UXA-18). Before FX-UI1b its rows kept their
/// language until the next edit and the buttons were disabled with no reason.
#[gpui::test]
fn the_bench_fields_follow_the_language_and_say_why(cx: &mut TestAppContext) {
    use hbs_view_bench::{BenchEditor, BenchEditorServices};
    let root = hbs_testkit::scratch_dir("fx-ui1b-bench-fields");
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
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let keep = slot.clone();
    let window = cx.open_window(size(px(780.), px(520.)), |window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        *keep.borrow_mut() = Some(look.clone());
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
    let Some(look) = slot.borrow_mut().take() else {
        panic!("the window's appearance");
    };
    let mut v = VisualTestContext::from_window(window.into(), cx);
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        v.debug_bounds("bench-save-unavailable:쓸 수 없음(저장할 변경 없음)")
            .is_some()
    );
    let korean = v.update(|_, cx| bench_texts(&editor, cx));
    assert!(
        korean.iter().any(|t| t.ends_with(" · 설정 스키마 없음")),
        "{korean:?}"
    );
    v.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    v.run_until_parked();
    v.update(|w, cx| w.draw(cx).clear(cx));
    let english = v.update(|_, cx| bench_texts(&editor, cx));
    assert!(
        english.iter().any(|t| t.ends_with(" · No settings schema")),
        "{english:?}"
    );
    assert!(
        !english.iter().any(|t| t.contains("설정 스키마 없음")),
        "{english:?}"
    );
    assert!(
        v.debug_bounds("bench-save-unavailable:Unavailable (no change to save)")
            .is_some()
    );
    drop(v);
    fs::remove_dir_all(root).unwrap();
}
