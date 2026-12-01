//! Each step of the new project wizard refuses what the declarations do not hold, at that step,
//! with the reason, and nothing is written (FX-NEWPRJ criterion 3); while a bench is connected
//! the welcome page's button is off with its reason, and a project made under a connection that
//! began meanwhile is not opened.

use std::sync::Arc;

use gpui::Entity;
use gpui::TestAppContext;
use hbs_station::{
    BenchObservation, BenchPhase, Known,
    fixtures::{BenchBarrier, attach_bench, publish},
};
use hbs_view_dut::{NewProjectField, NewProjectStep, NewProjectWizard};
use hbs_workspace::PackPlaceInputs;

use super::{Wizards, click, message, new_project, overlay, step, type_in};
use crate::scenario as editor;
use crate::support::{AppHarness, ScratchApp};

/// The assembly over the product place of the tests (the repository's std pack, read in place),
/// with no engine: nothing here starts a process.
pub(super) fn launch(cx: &mut TestAppContext, scratch: &ScratchApp) -> AppHarness {
    let places = PackPlaceInputs::new(Arc::from(hbs_workspace::fixtures::product_place()));
    let mut h = AppHarness::start(cx, scratch.inputs().with_pack_places(places))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.settle();
    h.main_window().draw();
    h
}

fn names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| {
            entry
                .expect("a folder entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn offered(
    h: &AppHarness,
    wizard: &Entity<NewProjectWizard>,
    field: NewProjectField,
) -> Vec<(String, Option<String>, Option<String>)> {
    h.cx.read(|cx| {
        wizard
            .read(cx)
            .offers(field, cx)
            .into_iter()
            .map(|o| (o.name, o.detail, o.refused))
            .collect()
    })
}

/// Presses `act`'s button and returns the status line it left.
fn press(h: &mut AppHarness, wizard: &Entity<NewProjectWizard>, id: &str) -> String {
    click(h, id);
    message(h, wizard)
}

const INVALID_NAME: &str = "이름 형식: 글자, 숫자, _이고 숫자로 시작하지 않음";

/// BB3-UI F1 (`ux.md` 4, J57): a step of the new project wizard taller than its window scrolls
/// with the kit's vertical bar over the form. Catches the form that scrolled without a bar
/// before.
#[gpui::test]
fn a_step_taller_than_its_window_shows_the_kit_bar(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-newprj-bar");
    let folder = scratch.root().join("projects");
    scratch.write(&folder.join("held").join("notes.txt"), b"EXAMPLE");
    let mut h = launch(cx, &scratch);
    let wizards = Wizards::watch(&mut h);
    new_project(&mut h, &folder);
    let wizard = wizards.last();
    let mut main = h.main_window();
    main.cx
        .simulate_resize(gpui::size(gpui::px(1000.), gpui::px(200.)));
    main.draw();
    let frame =
        h.cx.read(|cx| wizard.read(cx).scrollbar_frame())
            .expect("a low window scrolls the step with a bar");
    assert!(frame.content > frame.viewport, "{frame:?}");
    drop(h);
    scratch.finish();
}

/// Criterion 3: a folder that is not empty, a relative folder, a name that is no name, a type the
/// registry does not declare, a type without a twin, a safe position missing or not declared, a
/// draft whose start test would have no verdict line, a role that was not added, a limit kind
/// the type does not declare, a limit without a value and one whose unit no table holds: each is
/// refused at its step with the reason and the step stays. The pickers offer the declarations
/// (the type without a twin off with its reason, a type's positions with its default marked, the
/// role's limit kinds). Going back keeps what was typed and added; a later step is off with its
/// reason; Escape closes the wizard. Nothing is written into the folder at any point. Catches a
/// step that lets an undeclared value through to the files, a refusal without its reason, and a
/// write before [Create].
#[gpui::test]
fn each_step_refuses_what_the_declarations_do_not_hold_and_writes_nothing(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-newprj-steps");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let folder = scratch.root().join("projects");
    scratch.write(&folder.join("held").join("notes.txt"), b"EXAMPLE");
    let mut h = launch(cx, &scratch);
    let wizards = Wizards::watch(&mut h);
    new_project(&mut h, &folder);
    let wizard = wizards.last();
    // 1 Folder and project name.
    type_in(&mut h, &wizard, NewProjectField::Project, "held");
    assert_eq!(
        press(&mut h, &wizard, "new-project-next"),
        format!(
            "폴더 · 쓸 수 없음(폴더가 비어 있지 않음 · {})",
            folder.join("held").display()
        )
    );
    assert_eq!(step(&h, &wizard), NewProjectStep::Place);
    type_in(&mut h, &wizard, NewProjectField::Project, "1board");
    assert_eq!(
        press(&mut h, &wizard, "new-project-next"),
        format!("프로젝트 이름 · 쓸 수 없음({INVALID_NAME})")
    );
    type_in(&mut h, &wizard, NewProjectField::Project, "newboard");
    type_in(&mut h, &wizard, NewProjectField::Folder, "projects");
    assert_eq!(
        press(&mut h, &wizard, "new-project-next"),
        "폴더 · 쓸 수 없음(절대 폴더 경로 필요)"
    );
    assert_eq!(step(&h, &wizard), NewProjectStep::Place);
    type_in(
        &mut h,
        &wizard,
        NewProjectField::Folder,
        &folder.display().to_string(),
    );
    press(&mut h, &wizard, "new-project-next");
    assert_eq!(step(&h, &wizard), NewProjectStep::Profile);
    // 2 DUT profile.
    type_in(&mut h, &wizard, NewProjectField::Dut, "9board");
    assert_eq!(
        press(&mut h, &wizard, "new-project-next"),
        format!("DUT 프로필 이름 · 쓸 수 없음({INVALID_NAME})")
    );
    type_in(&mut h, &wizard, NewProjectField::Dut, "board");
    press(&mut h, &wizard, "new-project-next");
    assert_eq!(step(&h, &wizard), NewProjectStep::Roles);
    // 3 Roles: the registry's types, the one without a twin off with its reason.
    let twinless = "시뮬레이션 쌍둥이 없음(타입이 twin = \"none\"을 선언함)";
    let types: Vec<(String, Option<String>)> = offered(&h, &wizard, NewProjectField::Type)
        .into_iter()
        .map(|(name, _, refused)| (name, refused))
        .collect();
    assert_eq!(
        types,
        [
            ("can@1".to_owned(), None),
            ("console@1".to_owned(), None),
            ("debugger@1".to_owned(), None),
            ("raw@1".to_owned(), Some(twinless.to_owned())),
            ("relay@1".to_owned(), None),
            ("supply@1".to_owned(), None),
        ]
    );
    type_in(&mut h, &wizard, NewProjectField::Role, "main");
    type_in(&mut h, &wizard, NewProjectField::Type, "nothing@1");
    assert_eq!(
        press(&mut h, &wizard, "new-project-add-role"),
        "장비 타입 · 쓸 수 없음(레지스트리가 선언한 타입이 아님)"
    );
    type_in(&mut h, &wizard, NewProjectField::Type, "raw@1");
    assert_eq!(
        press(&mut h, &wizard, "new-project-add-role"),
        format!("장비 타입 · 쓸 수 없음({twinless})")
    );
    type_in(&mut h, &wizard, NewProjectField::Role, "ign");
    type_in(&mut h, &wizard, NewProjectField::Type, "relay@1");
    assert_eq!(
        offered(&h, &wizard, NewProjectField::Safe),
        [
            ("open".to_owned(), None, None),
            ("closed".to_owned(), None, None)
        ]
    );
    assert_eq!(
        press(&mut h, &wizard, "new-project-add-role"),
        "안전 위치 · 쓸 수 없음(안전 위치 필요: 타입에 기본 위치가 없음)"
    );
    type_in(&mut h, &wizard, NewProjectField::Safe, "half");
    assert_eq!(
        press(&mut h, &wizard, "new-project-add-role"),
        "안전 위치 · 쓸 수 없음(타입이 선언하지 않은 안전 위치 half)"
    );
    assert!(h.cx.read(|cx| wizard.read(cx).roles().is_empty()));
    // A debugger left as it is: its type's default position sends nothing to confirm.
    type_in(&mut h, &wizard, NewProjectField::Role, "probe");
    type_in(&mut h, &wizard, NewProjectField::Type, "debugger@1");
    type_in(&mut h, &wizard, NewProjectField::Safe, "");
    assert_eq!(
        offered(&h, &wizard, NewProjectField::Safe),
        [
            ("leave".to_owned(), Some("기본".to_owned()), None),
            ("halt".to_owned(), None, None),
            ("disconnect".to_owned(), None, None)
        ]
    );
    assert_eq!(
        press(&mut h, &wizard, "new-project-add-role"),
        "역할 probe 추가함"
    );
    assert_eq!(
        press(&mut h, &wizard, "new-project-next"),
        "시작 테스트가 확인할 안전 상태가 있는 역할이 없음"
    );
    assert_eq!(step(&h, &wizard), NewProjectStep::Roles);
    type_in(&mut h, &wizard, NewProjectField::Role, "main");
    type_in(&mut h, &wizard, NewProjectField::Type, "supply@1");
    press(&mut h, &wizard, "new-project-add-role");
    press(&mut h, &wizard, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Limits,
        "{}",
        message(&h, &wizard)
    );
    // 4 Limits: the roles added, the kinds of the role's type.
    let roles: Vec<String> = offered(&h, &wizard, NewProjectField::LimitRole)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(roles, ["probe", "main"]);
    type_in(&mut h, &wizard, NewProjectField::LimitRole, "ghost");
    assert_eq!(
        press(&mut h, &wizard, "new-project-apply-limit"),
        "한계의 역할 · 쓸 수 없음(추가한 역할이 아님)"
    );
    type_in(&mut h, &wizard, NewProjectField::LimitRole, "main");
    let kinds: Vec<String> = offered(&h, &wizard, NewProjectField::LimitKind)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(kinds, ["voltage", "current"]);
    type_in(&mut h, &wizard, NewProjectField::LimitKind, "torque");
    type_in(&mut h, &wizard, NewProjectField::Max, "3 A");
    assert_eq!(
        press(&mut h, &wizard, "new-project-apply-limit"),
        "한계 종류 · 쓸 수 없음(타입이 선언하지 않은 한계 종류 torque)"
    );
    type_in(&mut h, &wizard, NewProjectField::LimitKind, "voltage");
    type_in(&mut h, &wizard, NewProjectField::Max, "");
    assert_eq!(
        press(&mut h, &wizard, "new-project-apply-limit"),
        "최대값과 단위 · 쓸 수 없음(값과 단위 필요)"
    );
    type_in(&mut h, &wizard, NewProjectField::Max, "16 Q");
    let refused = press(&mut h, &wizard, "new-project-apply-limit");
    assert!(refused.starts_with("board.dut.toml · "), "{refused}");
    assert!(h.cx.read(|cx| wizard.read(cx).limits().is_empty()));
    // A later step is off with its reason; going back keeps what was typed and added.
    let mut main = h.main_window();
    main.draw();
    assert!(
        main.cx
            .debug_bounds("new-project-step-5-unavailable:쓸 수 없음(앞 단계를 먼저 마쳐야 함)")
            .is_some()
    );
    drop(main);
    click(&mut h, "new-project-step-1");
    assert_eq!(step(&h, &wizard), NewProjectStep::Place);
    let kept = h.cx.read(|cx| {
        let w = wizard.read(cx);
        (
            w.input(NewProjectField::Project)
                .read(cx)
                .value()
                .to_owned(),
            w.input(NewProjectField::Dut).read(cx).value().to_owned(),
            w.roles().len(),
        )
    });
    assert_eq!(kept, ("newboard".to_owned(), "board".to_owned(), 2));
    // Escape closes the wizard; nothing was written.
    let input =
        h.cx.read(|cx| wizard.read(cx).input(NewProjectField::Project));
    let mut main = h.main_window();
    let handle = main.update(|_, cx| gpui::Focusable::focus_handle(input.read(cx), cx));
    main.focus(&handle);
    main.key("escape");
    drop(main);
    h.settle();
    assert_eq!(overlay(&h), None);
    assert_eq!(names(&folder), ["held"]);
    assert_eq!(names(&folder.join("held")), ["notes.txt"]);
    drop(h);
    scratch.finish();
}

/// Connects the station's hand-driven peer as the open bench connection `7`, disarmed.
pub(super) fn connect(h: &mut AppHarness) -> BenchBarrier {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observation = Some(Arc::new(BenchObservation {
            session: 7,
            revision: Some(1),
            idle_time: None,
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            devices: vec![],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        }));
        publish(s, snapshot, cx);
    });
    h.settle();
    peer
}

/// While a bench is connected the welcome page's `새 프로젝트` is drawn off with the reason of
/// the other two and a press asks for no folder; a bench that connected while the wizard was
/// open leaves the project it writes there, not opened in place of the open workspace, and the
/// notice says so. Catches a new project opened under a bench connection.
#[gpui::test]
fn under_a_bench_connection_the_new_project_is_not_opened(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-newprj-busy");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let folder = scratch.root().join("projects");
    std::fs::create_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut h = launch(cx, &scratch);
    let wizards = Wizards::watch(&mut h);
    new_project(&mut h, &folder);
    let wizard = wizards.last();
    type_in(&mut h, &wizard, NewProjectField::Project, "newboard");
    click(&mut h, "new-project-next");
    type_in(&mut h, &wizard, NewProjectField::Dut, "board");
    click(&mut h, "new-project-next");
    type_in(&mut h, &wizard, NewProjectField::Role, "uart");
    type_in(&mut h, &wizard, NewProjectField::Type, "console@1");
    click(&mut h, "new-project-add-role");
    click(&mut h, "new-project-next");
    click(&mut h, "new-project-next");
    assert_eq!(
        step(&h, &wizard),
        NewProjectStep::Confirm,
        "{}",
        message(&h, &wizard)
    );
    let peer = connect(&mut h);
    click(&mut h, "new-project-create");
    let root = folder.join("newboard");
    assert_eq!(
        names(&root),
        [
            ".editorconfig",
            ".gitignore",
            "board.dut.toml",
            "board.sim.toml",
            "hbstudio.toml",
            "start.hbt"
        ]
    );
    assert_eq!(overlay(&h), None);
    let open = h.read(|a, cx| match &*a.models().project().read(cx).state() {
        hbs_workspace::ProjectState::Ready(snapshot) => Some(snapshot.root().to_path_buf()),
        _ => None,
    });
    assert_ne!(open, Some(root.clone()));
    let (_, last) = editor::notices(&h)
        .pop()
        .unwrap_or_else(|| panic!("no notice"));
    assert_eq!(
        last,
        format!(
            "프로젝트를 {}에 만들었고 열지 않음: 쓸 수 없음(벤치 연결 또는 실행 중)",
            root.display()
        )
    );
    // The button is off with the reason, and a press asks for no folder.
    let mut main = h.main_window();
    main.draw();
    assert!(
        main.cx
            .debug_bounds("welcome-action-3-unavailable:쓸 수 없음(벤치 연결 또는 실행 중)")
            .is_some()
    );
    drop(main);
    let welcome = h
        .read(|a, _| a.welcome_view())
        .unwrap_or_else(|| panic!("no welcome page"));
    welcome.update(&mut h.cx, |_, cx| {
        cx.emit(hbs_view_welcome::WelcomeAction::NewProject)
    });
    h.settle();
    assert!(!h.cx.did_prompt_for_paths());
    let (_, last) = editor::notices(&h)
        .pop()
        .unwrap_or_else(|| panic!("no notice"));
    assert_eq!(last, "쓸 수 없음(벤치 연결 또는 실행 중)");
    drop(peer);
    drop(h);
    scratch.finish();
}
