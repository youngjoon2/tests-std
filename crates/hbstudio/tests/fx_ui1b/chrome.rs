//! The window's chrome through the assembly: the palette's keys (FR-UXA-27, FR-ALL-22,
//! FR-UXB-29), the menu's disabled entry (FR-UXA-18), the safety button's reason (FX-UI2
//! request 4), the bench's state label (FR-UXA-24) and the window titles (FR-UXA-40).

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_station::{
    BenchObservation, BenchOperation, BenchPhase, Known,
    fixtures::{BenchBarrier, attach_bench, publish},
};
use hbs_workspace::NavTarget;

use crate::scenario::{open, palette_query, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// Makes the station hold an open bench connection `7` observed in `phase`, with `pending`.
fn bench(h: &mut AppHarness, phase: BenchPhase, pending: Option<BenchOperation>) -> BenchBarrier {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| attach_bench(s, 7, peer.clone(), cx));
    observe(h, phase, pending);
    peer
}

/// A new observation of the open connection `7` in `phase`, with `pending`.
fn observe(h: &mut AppHarness, phase: BenchPhase, pending: Option<BenchOperation>) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.pending = pending;
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(1),
            idle_time: None,
            closed: false,
            state: Known::Known(phase),
            fingerprint: Some("a".repeat(64)),
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        }));
        publish(s, snapshot, cx);
    });
    h.settle();
}

/// FR-UXA-27, FR-ALL-22, FR-UXB-29: catches palette rows of the assembly's commands without
/// their keys. Opened from the editor, `편집기: 찾기` shows Ctrl+F (the editor's table), and
/// `실행: 실행 시작`, `테스트 형식 전환` and `검토: 변경 열기` show the shell's F4, Ctrl+Alt+V and
/// Ctrl+Shift+R. Before FX-UI1b these rows had no key.
#[gpui::test]
fn the_palette_shows_the_keys_of_the_assemblys_commands(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-palette-keys");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    crate::scenario::focus_view(&mut h, id);
    for (title, key) in [
        ("편집기: 찾기", "Ctrl+F"),
        ("편집기: 다음 진단", "F8"),
        ("실행: 실행 시작", "F4"),
        ("테스트 형식 전환", "Ctrl+Alt+V"),
        ("검토: 변경 열기", "Ctrl+Shift+R"),
    ] {
        let picker = palette_query(&mut h, title);
        let hint = h.read(|_, cx| {
            picker
                .read(cx)
                .items()
                .iter()
                .find(|item| item.label.as_ref() == title)
                .and_then(|item| item.hint.clone())
        });
        assert_eq!(hint.as_deref(), Some(key), "{title}");
        h.main_window().key("escape");
        h.settle();
    }
}

/// FR-UXA-18: catches the app menu's `저장` drawn enabled with no document tab. Without one it
/// is disabled with `쓸 수 없음(열린 문서 탭 없음)`; with a document tab in front it is enabled.
/// Before FX-UI1b it was always enabled and a press only gave a notice.
#[gpui::test]
fn the_menus_save_is_disabled_without_a_document_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-menu-save");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let entries = |h: &AppHarness| {
        let menu = h.read(|a, cx| a.shell().unwrap().read(cx).menu());
        h.read(|_, cx| {
            menu.read(cx)
                .entries()
                .iter()
                .map(|entry| {
                    (
                        entry.label().to_owned(),
                        entry.is_enabled(),
                        entry
                            .reason_in(hbs_ui::UiLanguage::Korean)
                            .map(ToString::to_string),
                    )
                })
                .collect::<Vec<_>>()
        })
    };
    let save = |entries: &[(String, bool, Option<String>)]| entries[6].clone();
    assert_eq!(
        save(&entries(&h)),
        (
            "저장".to_owned(),
            false,
            Some("쓸 수 없음(열린 문서 탭 없음)".to_owned())
        )
    );
    let initial = entries(&h);
    for available in ["폴더 열기…", "새 문서…", "설정", "종료"] {
        assert!(
            initial
                .iter()
                .any(|(label, enabled, reason)| label == available && *enabled && reason.is_none()),
            "{available}"
        );
    }
    open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    assert_eq!(save(&entries(&h)), ("저장".to_owned(), true, None));
}

/// The Bench header must refresh its commands without opening a title-bar menu or changing tabs.
#[gpui::test]
fn the_bench_header_menu_rechecks_connection_and_pending_reasons_on_open(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("bench-header-menu");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let mut main = h.main_window();
    let shell = h.read(|a, _| a.shell().unwrap().clone());
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel("hbstudio.panel.bench", false, w, cx)
                .unwrap();
        })
    });
    let mut verify = |h: &mut AppHarness, enabled: bool| {
        main.key("ctrl-shift-p");
        h.settle();
        let reason = h.read(|_, cx| {
            let picker = shell.read(cx).palette().unwrap();
            picker
                .read(cx)
                .items()
                .iter()
                .find(|i| i.id.as_ref() == hbstudio::COMMAND_BENCH_CLOSE)
                .unwrap()
                .disabled_reason
                .clone()
        });
        assert_eq!(reason.is_none(), enabled);
        main.key("escape");
        main.draw();
        let trigger = main
            .cx
            .debug_bounds("shell-panel-menu-hbstudio.panel.bench")
            .unwrap();
        main.cx
            .simulate_click(trigger.center(), gpui::Modifiers::none());
        main.draw();
        let popup = main
            .cx
            .debug_bounds("menu-popup")
            .expect("header stays open after refresh");
        // The direct actions already in the panel body do not occupy the More menu.
        for title in ["탐색", "연결", "무장…", "안전 상태로"] {
            let words = Box::leak(hbs_ui::text_selector(title).into_boxed_str());
            assert!(
                main.cx
                    .debug_bounds(words)
                    .is_none_or(|r| !popup.contains(&r.center()))
            );
        }
        let name = main
            .cx
            .debug_bounds(Box::leak(
                hbs_ui::text_selector("연결 닫기").into_boxed_str(),
            ))
            .unwrap();
        assert!(popup.contains(&name.center()));
        if let Some(reason) = reason {
            let note = main
                .cx
                .debug_bounds(Box::leak(
                    format!("menu-note:연결 닫기:{reason}").into_boxed_str(),
                ))
                .unwrap();
            assert!(popup.contains(&note.center()) && name.right() <= note.left() + gpui::px(1.));
        }
        main.key("escape");
    };
    verify(&mut h, false);
    let _peer = bench(&mut h, BenchPhase::Disarmed, None);
    verify(&mut h, true);
    observe(&mut h, BenchPhase::Disarmed, Some(BenchOperation::MakeSafe));
    verify(&mut h, false);
}

/// FX-UI2 request 4 (FR-UXB-5) and FR-UXA-24 (the status bar's part): catches a safety button
/// drawn enabled while no request can go, and the bench's state word without its icon. While a
/// safety request waits for the engine the button is drawn disabled with
/// `쓸 수 없음(엔진 응답 대기)`, and the state word is a warning label; with nothing pending the
/// button is plain. Before FX-UI1b the button always looked enabled and the word was bare text.
#[gpui::test]
fn the_safety_button_and_the_bench_state_say_what_holds(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-safety-button");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let _peer = bench(&mut h, BenchPhase::Armed, Some(BenchOperation::MakeSafe));
    let mut main = h.main_window();
    main.draw();
    let reason = "bench-safe-unavailable:쓸 수 없음(엔진 응답 대기)";
    assert!(main.cx.debug_bounds(reason).is_some());
    let labels = main
        .cx
        .debug_bounds("status:triangle-alert.svg:무장됨 · 안전 상태로 · 요청됨 · 엔진 응답 대기");
    assert!(labels.is_some(), "the bench state is no warning label");
    observe(&mut h, BenchPhase::Disarmed, None);
    let mut main = h.main_window();
    main.draw();
    assert!(main.cx.debug_bounds(reason).is_none());
    assert!(main.cx.debug_bounds("status:info.svg:무장 안 됨").is_some());
}

/// FR-UXA-40: catches windows without a title. The main window is named `hbstudio` before a
/// folder is open and `{folder} / {file} — hbstudio` with a file in front; the settings window
/// is `설정 — hbstudio`. Before FX-UI1b neither window had a title.
#[gpui::test]
fn the_windows_are_named(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-titles");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let mut main = h.main_window();
    assert_eq!(main.cx.window_title().as_deref(), Some("hbstudio"));
    let root = scratch.project_root().to_path_buf();
    h.update(|a, cx| a.open_folder(&root, cx)).unwrap();
    h.settle();
    open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    let folder = root.file_name().unwrap().to_string_lossy().into_owned();
    let mut main = h.main_window();
    main.draw();
    let header = Box::leak(format!("studio-header-label-{folder}").into_boxed_str());
    assert!(
        main.cx
            .debug_bounds(header)
            .is_some_and(|bounds| bounds.size.width > gpui::px(0.)),
        "project header did not follow the open folder"
    );
    assert_eq!(
        main.cx.window_title(),
        Some(format!("{folder} — boot.hbt — hbstudio"))
    );
    crate::scenario::run_title(&mut h, "설정: 설정 열기");
    h.settle();
    let mut settings = h.settings_window();
    assert_eq!(
        settings.cx.window_title().as_deref(),
        Some("설정 — hbstudio")
    );
}

/// The tool bar keeps room for the scope; the diagnostic counts are the status bar's document
/// group, not the tool bar's (contract change UXR-C2, `ux.md` 1 「문서 묶음」, 4.8; package
/// UXR-RUN2: before, the counts stood right of the scope in the tool bar). Catches a count drawn
/// in the tool bar again and a tool bar that gives the scope no room.
#[gpui::test]
fn the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("toolbar-breadcrumb-and-counts");
    let script = "uses supply main\n\ntest Firmware startup\n  step Inspect LEDs\n    main.boost voltage=12V limit=2A\n";
    scratch.write(
        &scratch.project_path("tests/toolbar.hbt"),
        script.as_bytes(),
    );
    let mut h = start_scenario(cx, &scratch, None);
    let at = script.find("main.boost").unwrap();
    open(
        &mut h,
        &scratch,
        "tests/toolbar.hbt",
        NavTarget::Range {
            range: hbs_text::ByteRange { start: at, end: at },
            revision: None,
        },
    );
    let mut window = h.main_window();
    window
        .cx
        .simulate_resize(gpui::size(gpui::px(1400.), gpui::px(860.)));
    window.draw();
    let scope = window.cx.debug_bounds("source-toolbar-scope").unwrap();
    assert!(
        scope.size.width > gpui::px(65.),
        "no space for the current step: {scope:?}"
    );
    assert!(window.cx.debug_bounds("source-indicator-count-0").is_none());
    let strip = window.cx.debug_bounds("shell-editor-toolbar").unwrap();
    let status = window.cx.debug_bounds("shell-status-scroll").unwrap();
    let counts: Vec<_> = ["Error", "Warning", "Unresolved", "Hint"]
        .into_iter()
        .filter_map(|kind| {
            let selector: &'static str =
                Box::leak(format!("shell-status-diagnostic-{kind}").into_boxed_str());
            window.cx.debug_bounds(selector)
        })
        .collect();
    assert!(!counts.is_empty(), "no count in the status bar");
    for count in counts {
        assert!(
            status.contains(&count.center()) && !strip.contains(&count.center()),
            "{count:?} is not in the status bar {status:?}"
        );
    }
}

/// At +4 the converter's real product-pack notice is whole in the status bar's document group
/// (package UXR-RUN2: it left the tool bar), and the tool bar keeps the path's and the scope's
/// readable starts before the subview buttons.
#[gpui::test]
fn the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view(cx: &mut TestAppContext) {
    use gpui::{TextRun, font, px, size};

    let platform_text = gpui_platform::current_platform(false).text_system();
    let fonts = TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, platform_text);
    let scratch = ScratchApp::new("zoomed-csv-pack");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    for (from, to) in [
        (
            hbs_workspace::fixtures::example_project(),
            scratch.project_root(),
        ),
        (
            hbs_workspace::fixtures::product_place(),
            scratch.product_place(),
        ),
    ] {
        crate::support::engine::copy_folder(&from, to).unwrap();
    }
    let pack = scratch.product_place().join("example");
    for (file, bytes) in [
        (
            "pack.toml",
            include_bytes!("../../examples/uix/csv-pack.toml").as_slice(),
        ),
        (
            "csv-map.toml",
            include_bytes!("../../examples/uix/csv-map.toml").as_slice(),
        ),
        (
            "pulse.type.toml",
            include_bytes!("../../../../fixtures/s7/csv/pulse.type.toml").as_slice(),
        ),
    ] {
        scratch.write(&pack.join(file), bytes);
    }
    // The pair's `.hbt` under the slot rules (ADR 0067), which the CSV form converts.
    let script = include_str!("../../../../fixtures/s13/slot/csv/restated/action-event.hbt");
    scratch.write(
        &scratch.project_path("tests/action-event.hbt"),
        script.as_bytes(),
    );
    let profile = scratch.project_path("duts/ecu_a.dut.toml");
    let mut h = AppHarness::start(&fonts, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    h.update(|a, cx| {
        a.models().context().update(cx, |v, cx| {
            v.set(
                Some(profile.into()),
                None,
                Some(hbs_workspace::Target::Simulation),
                cx,
            )
        })
    });
    let at = script.find("test 1").unwrap();
    let doc = open(
        &mut h,
        &scratch,
        "tests/action-event.hbt",
        NavTarget::Range {
            range: hbs_text::ByteRange { start: at, end: at },
            revision: None,
        },
    );
    let shell = crate::scenario::shell(&h);
    let tab = h.read(|a, _| a.tab_of(doc).unwrap());
    let mut main = h.main_window();
    main.cx.simulate_resize(size(px(1600.), px(860.)));
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.set_subview(
                &tab,
                &hbs_shell::SubviewId::new("hbstudio.view.test-format").unwrap(),
                w,
                cx,
            )
        })
    })
    .unwrap();
    for _ in 0..4 {
        main.key("ctrl-=");
        h.settle();
    }
    let mut previous_path = None;
    for width in [1600., 1400.] {
        main.cx.simulate_resize(size(px(width), px(860.)));
        main.draw();
        let metrics = h.read(|_, cx| shell.read(cx).frame().metrics.unwrap());
        assert_eq!(
            (metrics.rem_pixels(1.), metrics.content_font_size()),
            (18., 19.)
        );
        let words = "Product location (unverified)";
        assert!(
            crate::scenario::frame(&h, doc)
                .strip()
                .iter()
                .any(|item| { item.text.as_ref() == "example: Product location (unverified)" })
        );
        let name = main
            .cx
            .debug_bounds("text:example")
            .expect("pack name in the document group");
        let group = main
            .cx
            .debug_bounds("shell-status-document-facts")
            .expect("the document group");
        let viewport = main
            .cx
            .debug_bounds("shell-editor-toolbar-content")
            .unwrap();
        let scope = main
            .cx
            .debug_bounds("source-toolbar-scope")
            .expect("current block breadcrumb");
        let trail = main.cx.debug_bounds("source-toolbar-breadcrumb").unwrap();
        let path = main.cx.debug_bounds("document-breadcrumb").unwrap();
        let folder = main.cx.debug_bounds("document-crumb-0:tests").unwrap();
        let file = main
            .cx
            .debug_bounds("document-crumb-1:action-event.hbt")
            .unwrap();
        let pack_state = main
            .cx
            .debug_bounds("text:Product location (unverified)")
            .unwrap();
        let (folder_min, file_min, scope_min, word_width) = main.update(|w, _| {
            let measure = |text: &'static str, size| {
                w.text_system()
                    .shape_line(
                        text.into(),
                        px(size),
                        &[TextRun {
                            len: text.len(),
                            font: font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            };
            (
                measure("t…", metrics.body_size()),
                measure("a…", metrics.body_size()),
                measure("1", metrics.body_size()),
                measure(words, metrics.secondary_size()),
            )
        });
        // Minimum child layout alone is insufficient: overflow_hidden on any ancestor
        // can hide the readable prefix even if the child retained its intrinsic width.
        let trail_clip = trail.intersect(&viewport);
        let path_clip = path.intersect(&trail_clip);
        for (label, bounds, parent_clip, needed) in [
            ("tests", folder, path_clip, folder_min),
            ("action-event.hbt", file, path_clip, file_min),
            ("scope 1", scope, trail_clip, scope_min),
            (words, pack_state, group, word_width),
        ] {
            let shown = bounds.intersect(&parent_clip);
            assert!(
                (shown.left() - bounds.left()).abs() <= px(0.1)
                    && shown.size.width + px(0.1) >= needed
                    && shown.size.height + px(1.) >= bounds.size.height,
                "window {width}, {label}: needs {needed:?} from its start; bounds {bounds:?}, visible {shown:?}, clip {parent_clip:?}; trail {trail:?}, path {path:?}, viewport {viewport:?}"
            );
        }
        assert!(
            folder.right() <= file.left()
                && file.intersect(&path_clip).right() <= scope.left()
                && name.right() <= pack_state.left(),
            "window {width}: folder {folder:?}, file {file:?}, scope {scope:?}, pack {name:?}, state {pack_state:?}"
        );
        assert!(
            group.contains(&name.center()) && !viewport.contains(&name.center()),
            "window {width}: pack name {name:?}, group {group:?}, tool bar {viewport:?}"
        );
        if let Some(wider) = previous_path {
            assert!(
                scope.size.width <= wider,
                "the breadcrumb should not grow at {width}"
            );
        }
        previous_path = Some(scope.size.width);
    }
    // At 1400 DIP the .hbt mapping is beyond Params. Drag the real scrollbar
    // to its end and check that the header and its source line move together.
    let grid = h.read(|_, cx| {
        shell
            .read(cx)
            .subview_body_for_test(&tab)
            .unwrap()
            .downcast::<hbs_view_source::TestFormatView>()
            .unwrap()
    });
    let frame = || h.read(|_, cx| grid.read(cx).csv_frame(cx).unwrap().0);
    let before = frame();
    let viewport = before.viewport.unwrap();
    assert_eq!(
        before.columns.len(),
        8,
        "expected the converted CSV: {:?}",
        h.read(|_, cx| grid.read(cx).csv_frame(cx).unwrap().1)
    );
    // The CSV's code is body size (review L1): at this width the table may fit whole. When it
    // does not, the real scrollbar brings the mapping column into view.
    if before.columns[7].right() <= viewport.right() + px(1.) {
        return;
    }
    let start = gpui::point(viewport.left() + px(5.), viewport.bottom() - px(3.));
    let end = gpui::point(viewport.right() - px(3.), start.y);
    main.cx
        .simulate_mouse_down(start, gpui::MouseButton::Left, gpui::Modifiers::none());
    main.draw();
    main.cx
        .simulate_mouse_move(end, gpui::MouseButton::Left, gpui::Modifiers::none());
    main.draw();
    main.cx
        .simulate_mouse_up(end, gpui::MouseButton::Left, gpui::Modifiers::none());
    main.draw();
    let after = frame();
    let mapping = after.columns[7];
    assert!(
        mapping.left() >= viewport.left() && mapping.right() <= viewport.right() + px(1.),
        "before {:?}, after {mapping:?}, viewport {viewport:?}, header {:?} -> {:?}",
        before.columns[7],
        before.header,
        after.header
    );
    let cell = main.cx.debug_bounds("csv-cell-0-7").unwrap();
    assert!(cell.left() >= mapping.left() && cell.right() <= mapping.right());
    assert_eq!(after.selected, before.selected);
}

#[gpui::test]
fn the_dut_form_shares_its_path_row_with_the_subview_choices(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("dut-form-breadcrumb");
    scratch.write(
        &scratch.project_path("duts/ecu_a.dut.toml"),
        include_bytes!("../../../../fixtures/s2/example/duts/ecu_a.dut.toml"),
    );
    let mut h = start_scenario(cx, &scratch, None);
    open(&mut h, &scratch, "duts/ecu_a.dut.toml", NavTarget::Start);
    let mut main = h.main_window();
    main.draw();
    let toolbar = main.cx.debug_bounds("shell-editor-toolbar").unwrap();
    let path = main.cx.debug_bounds("document-breadcrumb").unwrap();
    assert!(toolbar.contains(&path.center()));
    for selector in ["document-crumb-0:duts", "document-crumb-1:ecu_a.dut.toml"] {
        assert!(path.contains(&main.cx.debug_bounds(selector).unwrap().center()));
    }
    let open_file = main.cx.debug_bounds("dut-file-label").unwrap();
    assert!(
        toolbar.contains(&open_file.center()),
        "DUT actions share the path row"
    );
    assert!(main.cx.debug_bounds("shell-editor-run").is_none());
}

#[gpui::test]
fn project_and_conversation_headers_fit_the_default_docks(cx: &mut TestAppContext) {
    use gpui::{TextRun, font, px, size};
    // Measure the bundled Studio face on the headless window, as in the kit's font test.
    let platform_text = gpui_platform::current_platform(false).text_system();
    let native_fonts =
        TestAppContext::build_with_text_system(cx.dispatcher.clone(), None, platform_text);
    let scratch = ScratchApp::new("uix-dock-headings");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let project = scratch.root().join("bench-demo");
    std::fs::create_dir_all(&project).unwrap();
    let mut h = AppHarness::start(&native_fonts, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(&project, cx)).unwrap();
    h.settle();
    let shell = crate::scenario::shell(&h);
    let mut main = h.main_window();
    main.cx.simulate_resize(size(px(1400.), px(860.)));
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel("hbstudio.panel.conversation", false, w, cx)
        })
    })
    .unwrap();
    for (setting, lang) in crate::lang::LANGUAGES {
        crate::lang::set_language(&mut h, setting);
        main.draw();
        let subtitle = main
            .cx
            .debug_bounds("studio-header-label-bench-demo")
            .unwrap();
        let metrics = h.read(|_, cx| shell.read(cx).frame().metrics.unwrap());
        let measured = main.update(|w, _| {
            let name: gpui::SharedString = "bench-demo".into();
            w.text_system()
                .shape_line(
                    name.clone(),
                    px(metrics.body_size()),
                    &[TextRun {
                        len: name.len(),
                        font: font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        });
        assert!(
            subtitle.size.width >= measured,
            "{lang:?} project subtitle {subtitle:?} needs {measured:?}"
        );
        let head = main
            .cx
            .debug_bounds("shell-dock-header-hbstudio.panel.conversation")
            .unwrap();
        let add = main.cx.debug_bounds("new-conversation-icon").unwrap();
        let more = main
            .cx
            .debug_bounds("shell-panel-menu-hbstudio.panel.conversation")
            .unwrap();
        assert!(
            head.contains(&add.center())
                && add.right() <= more.left()
                && more.right() <= head.right(),
            "{head:?}: {add:?}, {more:?}"
        );
    }
    drop(h);
    scratch.finish();
}
