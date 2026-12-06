//! The diagnostics strip (`hbs_view_source.md` 9.4 item 4, 9.11 "띠"): the strip of each
//! variant of `analysis_example()`, `찾는 중` before the first analysis, `텍스트: 낡음` after
//! typing, and an analysis whose registry generation is not the current one (the text layer
//! stays current and its marks are drawn current).

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_view_source::StripKind;
use hbs_workspace::{AnalysisEvent, Freshness, NavTarget};

use super::given::{
    ANALYSIS_PATH, example, now, open_example, publish, rebased, texts, write_project_file,
};
use crate::support::ScenarioHarness;

#[gpui::test]
fn a_zoomed_toolbar_yields_path_space_before_the_pack_state(cx: &mut TestAppContext) {
    use gpui::{AnyView, Context, IntoElement, Render, Window, div, prelude::*, px, size};
    use hbs_ui::metrics::FontSize;

    struct Path;
    impl Render for Path {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .min_w_0()
                .text_ellipsis()
                .child("tests/scenarios/scenario-with-a-long-file-name.hbt")
        }
    }
    struct Host(AnyView);
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .font_family(hbs_ui::metrics::FONT_FAMILY)
                .child(self.0.clone())
        }
    }

    let mut harness = ScenarioHarness::new(cx, "source-toolbar-pack-width");
    let id = open_example(&mut harness);
    harness.set_language(hbs_ui::UiLanguage::English);
    let look = harness.ui.appearance.clone();
    harness.ui.cx.update(|_, cx| {
        look.update(cx, |a, cx| {
            a.set_fonts(FontSize::new(18).unwrap(), FontSize::new(19).unwrap(), cx)
        })
    });
    let example = example();
    let analysis = rebased(&mut harness, id, &example, &example.pack_note);
    publish(&mut harness, id, &analysis);
    let source = harness.view();
    let (_, win) = cx.add_window_view(|_, cx| {
        let path = cx.new(|_| Path);
        Host(source.update(cx, |view, cx| view.editor_toolbar(path, cx)))
    });
    let mut prior = None;
    for width in [337., 400., 500.] {
        win.simulate_resize(size(px(width), px(48.)));
        win.run_until_parked();
        win.update(|w, cx| w.draw(cx).clear(cx));
        let state = win
            .debug_bounds("text:Product location (unverified)")
            .expect("pack admission state");
        let metrics = look.read_with(win, |a, _| a.snapshot().metrics);
        let first = win.debug_bounds("source-indicator-0").unwrap();
        let first_number = win.debug_bounds("source-indicator-count-0").unwrap();
        let next = win.debug_bounds("source-indicator-1").unwrap();
        // The small icon step, then the tight step (package UXR-VIS).
        let icon_end = first.left() + px(metrics.row_icon_size());
        assert!((first_number.left() - icon_end - px(metrics.space())).abs() < px(1.));
        assert!((next.left() - first_number.right() - metrics.status_item_gap()).abs() < px(1.));
        let path_box = win.debug_bounds("source-toolbar-breadcrumb");
        let name_box = win
            .debug_bounds("text:std")
            .expect("pack name or its ellipsis");
        let visible = name_box.intersect(&gpui::Bounds::new(
            gpui::point(px(0.), px(0.)),
            size(px(width), px(48.)),
        ));
        assert!(
            visible.size.width >= px(10.) && visible.right() <= state.left(),
            "{width}: {visible:?}"
        );
        assert!(
            state.left() >= px(0.) && state.right() <= px(width + 1.),
            "{width}: {state:?}, path {path_box:?}, pack name {name_box:?}"
        );
        let path = win
            .debug_bounds("source-toolbar-breadcrumb")
            .expect("path and scope");
        if let Some(before) = prior {
            assert!(
                path.size.width > before,
                "breadcrumb did not grow at {width}"
            );
        }
        prior = Some(path.size.width);
    }
    harness.finish();
}

/// The source toolbar of the example document beside a path view of `PATH`, with the pack note
/// of `variant` and the caret in the test (so the toolbar names its scope), in a window of
/// `fonts` (UI, content) at each of `widths`, in English: the bounds of the path, the scope, the
/// pack name (when the pack has one) and the strip item of the verified pack (when it has one).
fn toolbar_at(
    cx: &mut TestAppContext,
    name: &str,
    fonts: Option<(i32, i32)>,
    verified: bool,
    widths: &[f32],
) -> Vec<ToolbarBounds> {
    toolbar_in(
        cx,
        name,
        fonts,
        hbs_ui::UiLanguage::English,
        verified,
        widths,
    )
}

/// [`toolbar_at`] in `lang`.
fn toolbar_in(
    cx: &mut TestAppContext,
    name: &str,
    fonts: Option<(i32, i32)>,
    lang: hbs_ui::UiLanguage,
    verified: bool,
    widths: &[f32],
) -> Vec<ToolbarBounds> {
    use gpui::{AnyView, Context, IntoElement, Render, Window, div, prelude::*, px, size};
    use hbs_ui::metrics::FontSize;

    struct Path;
    impl Render for Path {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .debug_selector(|| "toolbar-path".into())
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child("tests › analysis.hbt")
        }
    }
    struct Host(AnyView);
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .font_family(hbs_ui::metrics::FONT_FAMILY)
                .child(self.0.clone())
        }
    }

    let mut harness = ScenarioHarness::new(cx, name);
    let id = open_example(&mut harness);
    harness.set_language(lang);
    let look = harness.ui.appearance.clone();
    if let Some((ui, content)) = fonts {
        harness.ui.cx.update(|_, cx| {
            look.update(cx, |a, cx| {
                a.set_fonts(
                    FontSize::new(ui).unwrap_or_else(|e| panic!("UI size {ui}: {e:?}")),
                    FontSize::new(content)
                        .unwrap_or_else(|e| panic!("content size {content}: {e:?}")),
                    cx,
                )
            })
        });
    }
    let example = example();
    let mut variant = (*rebased(&mut harness, id, &example, &example.pack_note)).clone();
    if verified {
        let mut notes = variant.pack_notes.to_vec();
        notes[0].state = hbs_catalog::PackState::Product;
        variant.pack_notes = notes.into();
    }
    let analysis = Arc::new(variant);
    publish(&mut harness, id, &analysis);
    let at = harness
        .snapshot(id)
        .text
        .as_str()
        .find("main.on")
        .unwrap_or_else(|| panic!("the example has no main.on"));
    super::given::caret_at(&mut harness, at);
    harness.ui.draw();
    let source = harness.view();
    let (_, win) = cx.add_window_view(|_, cx| {
        let path = cx.new(|_| Path);
        Host(source.update(cx, |view, cx| view.editor_toolbar(path, cx)))
    });
    // `debug_bounds` takes a selector that lives as long as the test.
    let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    let strip = harness.frame().strip().to_vec();
    let verified_item: Option<&'static str> = strip
        .iter()
        .position(|item| item.kind == StripKind::VerifiedPack)
        .map(|i| leak(format!("source-indicator-{i}")));
    let pack_item: Option<&'static str> = strip
        .iter()
        .position(|item| item.kind == StripKind::Pack)
        .map(|i| leak(format!("source-pack-{i}")));
    let count_items: Vec<(&'static str, &'static str)> = strip
        .iter()
        .enumerate()
        .filter(|(_, item)| matches!(item.kind, StripKind::Count(_)))
        .map(|(i, _)| {
            (
                leak(format!("source-indicator-{i}")),
                leak(format!("source-indicator-count-{i}")),
            )
        })
        .collect();
    let mut found = Vec::new();
    for &width in widths {
        win.simulate_resize(size(px(width), px(48.)));
        win.run_until_parked();
        win.update(|w, cx| w.draw(cx).clear(cx));
        let mut place = |selector: &'static str| {
            win.debug_bounds(selector)
                .unwrap_or_else(|| panic!("{selector} at {width}"))
        };
        let strip = place("source-toolbar");
        let trail = place("source-toolbar-breadcrumb");
        let counts = count_items
            .iter()
            .map(|&(item, number)| (place(item), place(number)))
            .collect();
        let pack = pack_item.map(&mut place);
        let toolbar_height = look.read_with(win, |a, _| a.snapshot().metrics.tab_height());
        found.push(ToolbarBounds {
            width: px(width),
            strip,
            trail,
            counts,
            pack,
            toolbar_height,
            path: win
                .debug_bounds("toolbar-path")
                .unwrap_or_else(|| panic!("the path at {width}")),
            scope: win
                .debug_bounds("source-toolbar-scope")
                .unwrap_or_else(|| panic!("the scope at {width}")),
            pack_name: win.debug_bounds("text:std"),
            verified: verified_item.and_then(|selector| win.debug_bounds(selector)),
            icon: look.read_with(win, |a, _| a.snapshot().metrics.rem_pixels(0.85)),
            scope_words: win
                .debug_bounds("text:전원 켜기")
                .unwrap_or_else(|| panic!("the scope's words at {width}")),
            scope_natural: {
                let size = look.read_with(win, |a, _| a.snapshot().metrics.body_size());
                win.update(|w, _| {
                    w.text_system()
                        .shape_line(
                            "전원 켜기".into(),
                            px(size),
                            &[gpui::TextRun {
                                len: "전원 켜기".len(),
                                font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                                ..Default::default()
                            }],
                            None,
                        )
                        .width
                })
            },
        });
    }
    harness.finish();
    found
}

struct ToolbarBounds {
    width: gpui::Pixels,
    /// The whole toolbar, which clips what it cannot hold.
    strip: gpui::Bounds<gpui::Pixels>,
    /// The path and the scope.
    trail: gpui::Bounds<gpui::Pixels>,
    /// Each count's item (its icon and number) and its number.
    counts: Vec<(gpui::Bounds<gpui::Pixels>, gpui::Bounds<gpui::Pixels>)>,
    /// The group of the pack that needs admission (its icon, name and state), when there is one.
    pack: Option<gpui::Bounds<gpui::Pixels>>,
    /// The shell's toolbar height at the window's size.
    toolbar_height: f32,
    path: gpui::Bounds<gpui::Pixels>,
    scope: gpui::Bounds<gpui::Pixels>,
    pack_name: Option<gpui::Bounds<gpui::Pixels>>,
    verified: Option<gpui::Bounds<gpui::Pixels>>,
    /// The width of a strip icon at the window's size.
    icon: f32,
    /// The scope's words (the test's title) and their shaped width.
    scope_words: gpui::Bounds<gpui::Pixels>,
    scope_natural: gpui::Pixels,
}

/// R1 of package FU3-PLAN (UIX owner check 2): while the toolbar has room, the path, the scope
/// and the pack name are as wide as in a toolbar with plenty of room: nothing is cut beside
/// spare room. Before, the path was held to 40 % of its group and the group claimed 32 rem, so
/// at the default size the path read `tests › action-event.h… › 1` and the pack name `ex…`
/// beside 184 px of nothing.
#[gpui::test]
fn the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room(cx: &mut TestAppContext) {
    let [wide, room] = toolbar_at(cx, "source-toolbar-room", None, false, &[1400., 620.])
        .try_into()
        .unwrap_or_else(|_| panic!("two widths"));
    let name = |b: &ToolbarBounds| b.pack_name.expect("the pack name").size.width;
    for (what, full, here) in [
        ("path", wide.path.size.width, room.path.size.width),
        ("scope", room.scope_natural, room.scope_words.size.width),
        ("pack name", name(&wide), name(&room)),
    ] {
        assert!(
            here >= full - gpui::px(0.5),
            "the {what} is cut to {here:?} of {full:?} with room left"
        );
    }
    assert!(room.scope.right() < room.pack_name.unwrap().left());
}

/// R2 of package FU3-PLAN: at the largest zoom the strip icon of a verified pack keeps the size
/// of the other strip icons at every width of the toolbar (the zoomed test above), while the
/// path gives its room. Before, the icon's item shrank and the cube was 9 px beside 15 px icons.
#[gpui::test]
fn a_zoomed_toolbar_keeps_the_size_of_the_verified_pack_icon(cx: &mut TestAppContext) {
    for bounds in toolbar_at(
        cx,
        "source-toolbar-verified",
        Some((18, 19)),
        true,
        &[337., 400., 500.],
    ) {
        let verified = bounds.verified.expect("the verified pack's item");
        assert!(
            verified.size.width >= gpui::px(bounds.icon - 0.5),
            "{verified:?} is narrower than an icon of {}",
            bounds.icon
        );
    }
}

/// J86 (B-F1 of the independent review of FU3): with a scope and the unverified pack `std`, at
/// the largest zoom, the default size and the least size, in both languages, each count's icon
/// and number are drawn whole inside the toolbar, left of the pack's icon, name and state and
/// apart from the path and the scope, and the toolbar keeps within the shell's toolbar height:
/// the counts go under the path when the least path, the scope and the counts do not fit on
/// one line beside the pack. Before, the group of the path and the counts could be narrower
/// than the counts, and at +4 in English the pack's cube and name were drawn over the warning
/// count (`uc04-csv-table-en-dark-zoom+4.png`).
#[gpui::test]
fn the_counts_stay_whole_and_apart_from_the_pack_beside_a_scope(cx: &mut TestAppContext) {
    use hbs_ui::UiLanguage::{English, Korean};
    /// The fonts (UI, content; `None` the defaults), the language and the widths of a case.
    type Case = (Option<(i32, i32)>, hbs_ui::UiLanguage, &'static [f32]);
    let cases: [Case; 4] = [
        // From the least width that holds the counts and the pack's least items (the least
        // path, the scope and the pack's items: 404 px at +4 in English), on two lines and then
        // on one.
        (Some((18, 19)), English, &[405., 420., 450., 500., 620.]),
        (Some((18, 19)), Korean, &[245., 260., 300., 340., 400.]),
        (None, English, &[315., 340., 360., 420.]),
        (Some((12, 12)), Korean, &[165., 180., 220., 260., 320.]),
    ];
    for (n, (fonts, lang, widths)) in cases.into_iter().enumerate() {
        // Whether the counts stood under the path at each width.
        let mut under = Vec::new();
        for bounds in toolbar_in(
            cx,
            &format!("source-toolbar-counts-{n}"),
            fonts,
            lang,
            false,
            widths,
        ) {
            let at = format!("{lang:?} {fonts:?} at {:?}", bounds.width);
            let strip = bounds.strip;
            let pack = bounds
                .pack
                .unwrap_or_else(|| panic!("the pack's items, {at}"));
            assert!(!bounds.counts.is_empty(), "{at}");
            assert!(
                strip.size.height <= gpui::px(bounds.toolbar_height + 0.5),
                "{at}: {strip:?} is taller than the toolbar"
            );
            let near = gpui::px(0.5);
            for (item, number) in &bounds.counts {
                assert!(
                    item.left() >= strip.left() - near
                        && item.right() <= strip.right() + near
                        && item.top() >= strip.top() - near
                        && item.bottom() <= strip.bottom() + near,
                    "{at}: the count {item:?} is cut by the toolbar {strip:?}"
                );
                assert!(
                    number.left() >= item.left() - near && number.right() <= item.right() + near,
                    "{at}: the number {number:?} is out of its item {item:?}"
                );
                assert!(
                    item.right() <= pack.left() + near,
                    "{at}: the count {item:?} is under the pack's items {pack:?}"
                );
                assert!(
                    item.left() >= bounds.trail.right() - near
                        || item.top() >= bounds.trail.bottom() - near,
                    "{at}: the count {item:?} is under the path {:?}",
                    bounds.trail
                );
                assert_eq!(item.top(), bounds.counts[0].0.top(), "{at}: one line");
            }
            under.push(bounds.counts[0].0.top() >= bounds.trail.bottom() - near);
        }
        // Each case has widths of both shapes: the counts beside the scope, and under it.
        assert!(
            under.contains(&true) && under.contains(&false),
            "{lang:?} {fonts:?}: {under:?}"
        );
    }
}

/// The four counts of an analysis whose three layers ran, with the example's two findings.
const COUNTS: [&str; 2] = ["문제 1", "경고 1"];

/// Catches a strip that is empty or says "no problems" before the first analysis: it is one
/// `찾는 중`.
#[gpui::test]
fn the_strip_waits_for_the_first_analysis(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-strip-pending");
    write_project_file(
        &harness,
        ANALYSIS_PATH,
        hbs_workspace::fixtures::ANALYSIS_TEXT.as_bytes(),
    );
    harness.open(ANALYSIS_PATH, NavTarget::Start);
    let at_open = harness.frame_at_open();
    assert_eq!(texts(at_open.strip()), vec!["찾는 중"]);
    assert_eq!(at_open.strip()[0].kind, StripKind::Pending);
    assert_eq!(at_open.analysis(), None);
    assert_eq!(at_open.freshness(), None);
    harness.finish();
}

/// Catches a strip that does not follow the analysis it was given: each variant of the
/// example gives its own items (the reasons of the layers that did not run and no count of
/// 0 then, the pack note, the files read from their saved bytes), and an analysis bound to
/// no registry while one is current is stale in the two layers that need one.
#[gpui::test]
fn each_variant_of_the_example_gives_its_strip(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-strip-variants");
    let id = open_example(&mut harness);
    // The variants bound to a registry are moved onto the current generation; the two bound
    // to none stay so while one is current (`given::rebased`).
    assert!(now(&mut harness, id).registry.is_some());
    let example = example();
    let stale_two = |reason: &str| {
        vec![
            "문제 1".to_owned(),
            "경고 1".to_owned(),
            format!("레지스트리: 쓸 수 없음({reason})"),
            "레지스트리: 낡음".to_owned(),
            format!("DUT 프로필과 벤치: 쓸 수 없음({reason})"),
            "DUT 프로필과 벤치: 낡음".to_owned(),
        ]
    };
    let bench = |reason: &str| {
        vec![
            "문제 1".to_owned(),
            "경고 1".to_owned(),
            format!("DUT 프로필과 벤치: 쓸 수 없음({reason})"),
        ]
    };
    let counts = || COUNTS.map(str::to_owned).to_vec();
    let mut pack = counts();
    pack.push("std: 제품 자리(미검증)".to_owned());
    let cases: Vec<(&str, _, Vec<String>, [Freshness; 3])> = vec![
        ("done", &example.done, counts(), [Freshness::Current; 3]),
        (
            "registry loading",
            &example.unavailable[0],
            stale_two("레지스트리를 읽는 중"),
            [Freshness::Current, Freshness::Stale, Freshness::Stale],
        ),
        (
            "project file",
            &example.unavailable[1],
            // The cause goes with the words (FX-GEN-W; FX-UI1b request 2).
            stale_two(
                "프로젝트 파일에 문제가 있음 · C:\\hbs-fixture\\프로젝트 폴더\\hbstudio.toml: 액세스가 거부되었습니다. (os error 5)",
            ),
            [Freshness::Current, Freshness::Stale, Freshness::Stale],
        ),
        (
            "no DUT profile",
            &example.unavailable[2],
            bench("DUT 프로필을 고르지 않음"),
            [Freshness::Current; 3],
        ),
        (
            "DUT profile not read",
            &example.unavailable[3],
            // The cause goes with the words (FR-UXA-44).
            bench(
                "DUT 프로필을 읽지 못함 · C:\\hbs-fixture\\프로젝트 폴더\\duts\\ecu_a.dut.toml · 운영체제 원문: 지정된 파일을 찾을 수 없습니다. (os error 2)",
            ),
            [Freshness::Current; 3],
        ),
        (
            "pack note",
            &example.pack_note,
            pack,
            [Freshness::Current; 3],
        ),
    ];
    for (name, variant, expected, freshness) in cases {
        let analysis = rebased(&mut harness, id, &example, variant);
        publish(&mut harness, id, &analysis);
        harness.ui.draw();
        let frame = harness.frame();
        assert_eq!(texts(frame.strip()), expected, "{name}");
        assert_eq!(frame.analysis(), Some(&analysis.key), "{name}");
        assert_eq!(frame.freshness(), Some(freshness), "{name}");
    }
    // The files beside the document the analysis read from their saved bytes.
    let analysis = rebased(&mut harness, id, &example, &example.with_inputs);
    publish(&mut harness, id, &analysis);
    let paths: Arc<[Arc<std::path::Path>]> = analysis
        .inputs
        .iter()
        .map(|input| Arc::clone(&input.path))
        .collect();
    super::given::emit(&mut harness, AnalysisEvent::UnsavedInputs { id, paths });
    harness.ui.draw();
    let mut expected = counts();
    expected.push("저장된 내용 기준: ecu_b.dut.toml, ecu_a.dut.toml".to_owned());
    assert_eq!(texts(harness.frame().strip()), expected, "unsaved inputs");
    assert_eq!(
        harness.frame().strip().last().map(|item| item.kind),
        Some(StripKind::UnsavedInputs)
    );
    harness.finish();
}

/// Catches a strip that waits for the next analysis to say the text changed: the `Stale`
/// that typing causes makes every layer `낡음` at once, before any background work runs; the
/// counts of the analysis held stay.
#[gpui::test]
fn typing_makes_the_strip_stale_at_once(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-strip-typing");
    let id = open_example(&mut harness);
    let example = example();
    let analysis = rebased(&mut harness, id, &example, &example.done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    harness.focus_view();
    let end = harness.snapshot(id).text.as_bytes().len();
    super::given::caret_at(&mut harness, end);
    // `press` runs no background work: no analysis of the new text can be published.
    harness.ui.press("space");
    let frame = harness.frame();
    let mut expected = COUNTS.map(str::to_owned).to_vec();
    expected.extend(
        [
            "텍스트: 낡음",
            "레지스트리: 낡음",
            "DUT 프로필과 벤치: 낡음",
        ]
        .map(str::to_owned),
    );
    assert_eq!(texts(frame.strip()), expected);
    assert_eq!(frame.freshness(), Some([Freshness::Stale; 3]));
    harness.finish();
}

/// Catches decorations drawn stale for a layer other than the text: an analysis whose
/// registry generation is not the current one is stale in the registry and bench layers
/// only; its marks are drawn current, and a `Stale` event of the same state changes nothing.
#[gpui::test]
fn another_registry_generation_leaves_the_text_layer_current(cx: &mut TestAppContext) {
    let mut harness = ScenarioHarness::new(cx, "vs-p2-strip-registry");
    let id = open_example(&mut harness);
    let example = example();
    let current = now(&mut harness, id).registry;
    let mut done = (*rebased(&mut harness, id, &example, &example.done)).clone();
    done.key.registry = Some(Generation(99));
    assert_ne!(done.key.registry, current);
    let analysis = Arc::new(done);
    publish(&mut harness, id, &analysis);
    harness.ui.draw();
    let mut expected = COUNTS.map(str::to_owned).to_vec();
    expected.extend(["레지스트리: 낡음", "DUT 프로필과 벤치: 낡음"].map(str::to_owned));
    let frame = harness.frame();
    assert_eq!(texts(frame.strip()), expected);
    assert_eq!(
        frame.freshness(),
        Some([Freshness::Current, Freshness::Stale, Freshness::Stale])
    );
    assert!(!frame.editor().decorations.stale);
    assert_eq!(frame.editor().marks.len(), 2);
    assert!(frame.editor().marks.iter().all(|mark| !mark.stale));
    super::given::emit(&mut harness, AnalysisEvent::Stale { id });
    harness.ui.draw();
    assert_eq!(texts(harness.frame().strip()), expected);
    assert!(
        harness
            .frame()
            .editor()
            .marks
            .iter()
            .all(|mark| !mark.stale)
    );
    harness.finish();
}
