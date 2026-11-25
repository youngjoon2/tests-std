//! The palette's new rows (FR-UXA-56, FR-GAP-17, FR-GAP-11, FR-GAP-16, FR-UXA-58): ways to
//! what had no palette row, each disabled with its reason while it cannot run, and the name and
//! extension a new document gets.

use gpui::TestAppContext;
use hbs_workspace::NavTarget;

use crate::scenario::{notices, open, palette_query, press, run_title, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};

/// The reason of the palette's row `title`; `None` for an enabled row.
fn reason(h: &mut AppHarness, title: &str) -> Option<String> {
    let picker = palette_query(h, title);
    let found = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .find(|item| item.label.as_ref() == title)
            .map(|item| item.disabled_reason.as_ref().map(|r| r.to_string()))
    });
    h.main_window().key("escape");
    h.settle();
    match found {
        Some(reason) => reason,
        None => panic!("no palette row {title}"),
    }
}

/// The left region's active panel.
fn left_panel(h: &AppHarness) -> Option<String> {
    let shell = h.read(|a, _| a.shell().unwrap());
    h.read(|_, cx| shell.read(cx).frame().active_panels[hbs_shell::Region::Left.index()].clone())
        .map(|id| id.to_string())
}

/// FR-UXA-56, FR-GAP-17: catches panels and choices the palette cannot reach. `탐색: 탐색
/// 보기` and `벤치: 벤치 패널 보기` make their panel the left one; `작업공간: 대상 고르기` asks for
/// the target; a bench operation with no connection is listed disabled with
/// `쓸 수 없음(연결 안 됨)`; the conversation's close without a session with its reason. Before
/// FX-UI1b none of these rows existed.
#[gpui::test]
fn the_palette_reaches_panels_choices_and_the_bench_panels_buttons(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-palette-reach");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    run_title(&mut h, "벤치: 벤치 패널 보기");
    h.settle();
    assert_eq!(left_panel(&h).as_deref(), Some("hbstudio.panel.bench"));
    run_title(&mut h, "탐색: 탐색 보기");
    h.settle();
    assert_eq!(left_panel(&h).as_deref(), Some("hbstudio.panel.explorer"));
    assert_eq!(
        reason(&mut h, "벤치: 무장").as_deref(),
        Some("쓸 수 없음(연결 안 됨)")
    );
    assert_eq!(
        reason(&mut h, "벤치: 안전 상태로").as_deref(),
        Some("쓸 수 없음(연결 안 됨)")
    );
    assert_eq!(reason(&mut h, "벤치: 연결"), None);
    assert_eq!(
        reason(&mut h, "대화: 세션 닫기").as_deref(),
        Some("쓸 수 없음(열린 에이전트 세션 없음)")
    );
    assert_eq!(reason(&mut h, "작업공간: 벤치 파일 고르기"), None);
    run_title(&mut h, "작업공간: 대상 고르기");
    h.settle();
    let overlay = h.read(|a, cx| a.shell().unwrap().read(cx).overlay());
    assert_eq!(
        overlay,
        Some(hbs_shell::ShellOverlay::Prompt {
            id: "hbstudio.choose-target".into()
        })
    );
}

/// FR-UXA-36, FR-GAP-16: catches recent folders that are kept and never offered. After two
/// folders were opened, `프로젝트: 최근 폴더 열기` lists both, the latest first, and choosing the
/// second opens it again; the welcome page lists them too, and its choice opens one. Without a
/// recent folder the row is disabled with `쓸 수 없음(최근 폴더 없음)`. Before FX-UI1b no screen
/// or command offered them.
#[gpui::test]
fn recent_folders_are_offered_in_the_palette_and_the_welcome_page(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-recent");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    assert_eq!(
        reason(&mut h, "프로젝트: 최근 폴더 열기").as_deref(),
        Some("쓸 수 없음(최근 폴더 없음)")
    );
    let first = scratch.project_root().to_path_buf();
    let second = scratch.root().join("other");
    std::fs::create_dir_all(&second).unwrap();
    h.update(|a, cx| a.open_folder(&first, cx)).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(&second, cx)).unwrap();
    h.settle();
    let root = |h: &AppHarness| {
        h.read(|a, cx| match &*a.models().project().read(cx).state() {
            hbs_workspace::ProjectState::Ready(s) => Some(s.root().to_path_buf()),
            hbs_workspace::ProjectState::Scanning { root, .. } => Some(root.to_path_buf()),
            _ => None,
        })
    };
    assert_eq!(root(&h), Some(second.clone()));
    run_title(&mut h, "프로젝트: 최근 폴더 열기");
    h.settle();
    let mut main = h.main_window();
    main.draw();
    main.key("down");
    main.key("enter");
    h.settle();
    assert_eq!(root(&h), Some(first.clone()));
    let welcome = h.read(|a, _| a.welcome_view().unwrap());
    let offered: Vec<String> = h.read(|_, cx| {
        welcome
            .read(cx)
            .recent()
            .iter()
            .map(|(_, path)| path.to_string())
            .collect()
    });
    assert_eq!(
        offered,
        [first.display().to_string(), second.display().to_string()]
    );
    welcome.update(&mut h.cx, |_, cx| {
        cx.emit(hbs_view_welcome::WelcomeRecent(1))
    });
    h.settle();
    assert_eq!(root(&h), Some(second));
}

/// FR-GAP-11: catches a document that can be put into the standard form only by `hbs fmt`.
/// `편집기: 문서 정리` gives the text the standard form as one step that one undo takes back; a
/// text with a structure error is not changed and the notice says why. Before FX-UI1b the
/// palette had no such command.
#[gpui::test]
fn format_document_writes_the_standard_form_as_one_step(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-format");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let file = "tests/loose.hbt";
    let loose = "test Loose\n    step One\n        wait   1 s\n";
    scratch.write(&scratch.project_path(file), loose.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    run_title(&mut h, "편집기: 문서 정리");
    h.settle();
    let formatted = "test Loose\n  step One\n    wait 1 s\n";
    assert_eq!(text(&h, id).as_str(), formatted);
    let documents = h.read(|a, _| a.models().documents().clone());
    documents.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
    h.settle();
    assert_eq!(text(&h, id).as_str(), loose);
    let broken = "test Broken\n      step Deep\n  wait 1 s\n";
    let other = "tests/broken.hbt";
    scratch.write(&scratch.project_path(other), broken.as_bytes());
    let broken_id = open(&mut h, &scratch, other, NavTarget::Start);
    run_title(&mut h, "편집기: 문서 정리");
    h.settle();
    assert_eq!(text(&h, broken_id).as_str(), broken);
    let (_, last) = notices(&h).pop().unwrap();
    assert_eq!(
        last,
        "편집기: 문서 정리: 쓸 수 없음(글에 문법이나 구조 오류가 있음)"
    );
}

/// FR-UXA-58 (the name and the extension): catches a new document made without `.hbt`. A
/// name given without an extension in the new-path window is made with `.hbt`; one with an
/// extension is kept. Before FX-UI1b `first` was made as a file without an extension.
#[gpui::test]
fn a_new_document_without_an_extension_is_a_test(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-new-document");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    for (typed, made) in [("first", "first.hbt"), ("notes.txt", "notes.txt")] {
        run_title(&mut h, "파일: 새 문서");
        h.settle();
        let chosen = scratch.project_path(&format!("tests/{typed}"));
        h.cx.simulate_new_path_selection(move |_| Some(chosen));
        h.settle();
        let path = scratch.project_path(&format!("tests/{made}"));
        let open = h.read(|a, cx| {
            let documents = a.models().documents().read(cx);
            documents
                .ids()
                .into_iter()
                .any(|id| documents.snapshot(id).is_some_and(|s| *s.path == *path))
        });
        assert!(open, "{made} is not open");
    }
    press(&mut h, "escape");
}
