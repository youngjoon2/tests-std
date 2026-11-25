//! A new project that starts in simulation without devices (package FX-NEWPRJ, FR-GAP-3;
//! `hbs_workspace.md` 27.3.2): the types a role chooses from, the files the writer composes
//! (compared with the hand reference `fixtures/s9/new_project/`), the start test it makes from
//! the types' declarations, what it refuses, and the folder it writes into.
//!
//! The registry is the supply's over the product place of the tests (the repository's std pack,
//! read in place), with no folder open or with the demo project open.

use std::fs;
use std::path::{Path, PathBuf};

use gpui::TestAppContext;
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, TypeId};
use hbs_workspace::{
    NewProject, NewProjectLimit, NewProjectRole, RegistryReady, RegistryState, create_new_project,
    new_project_place, new_project_types,
};

use crate::support::{Scratch, Services, demo_project, files_under};

/// The hand reference of the files of the acceptance case, in the order they are written.
const REFERENCE: [(&str, &[u8]); 6] = [
    (
        "hbstudio.toml",
        include_bytes!("../../../../fixtures/s9/new_project/hbstudio.toml"),
    ),
    (
        "board.dut.toml",
        include_bytes!("../../../../fixtures/s9/new_project/board.dut.toml"),
    ),
    (
        "board.sim.toml",
        include_bytes!("../../../../fixtures/s9/new_project/board.sim.toml"),
    ),
    (
        "start.hbt",
        include_bytes!("../../../../fixtures/s9/new_project/start.hbt"),
    ),
    (
        ".gitignore",
        include_bytes!("../../../../fixtures/s9/new_project/.gitignore"),
    ),
    (
        ".editorconfig",
        include_bytes!("../../../../fixtures/s9/new_project/.editorconfig"),
    ),
];

fn name(text: &str) -> Name {
    Name::new(text).unwrap_or_else(|| panic!("{text} is no name"))
}

fn id(text: &str) -> TypeId {
    TypeId::parse(text).unwrap_or_else(|| panic!("{text} is no type id"))
}

fn role(role: &str, kind: &str, safe: Option<&str>) -> NewProjectRole {
    NewProjectRole {
        name: name(role),
        kind: id(kind),
        safe: safe.map(name),
    }
}

fn limit(role: &str, kind: &str, min: Option<&str>, max: &str) -> NewProjectLimit {
    NewProjectLimit {
        role: name(role),
        kind: name(kind),
        min: min.map(str::to_owned),
        max: max.to_owned(),
    }
}

/// The acceptance case: two roles of one type, one limit with a minimum and a maximum.
fn acceptance() -> NewProject {
    NewProject {
        dut: name("board"),
        roles: vec![
            role("main", "supply@1", None),
            role("aux", "supply@1", None),
        ],
        limits: vec![limit("main", "voltage", Some("9 V"), "16 V")],
    }
}

/// The supply's registry over the tests' product place, with `folder` open when given.
fn ready(cx: &mut TestAppContext, folder: Option<&Path>) -> RegistryReady {
    let services = Services::new(&hbs_files::fixtures::product_place(), cx);
    if let Some(folder) = folder {
        let opened = services
            .project
            .update(cx, |project, cx| project.open_folder(folder, cx));
        assert_eq!(opened, Ok(()));
    }
    cx.run_until_parked();
    let state = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    match &*state {
        RegistryState::Ready(ready) => ready.clone(),
        other => panic!("the registry is not ready: {other:?}"),
    }
}

fn refusal(project: &NewProject, ready: &RegistryReady) -> LocalizedText {
    match project.compose(ready) {
        Ok(files) => panic!("composed: {:?}", files.files()),
        Err(refusal) => refusal,
    }
}

/// The acceptance case (FX-NEWPRJ criterion 1): the writer's six files are the hand reference
/// byte for byte, in that order, and written into an absent folder they are all the folder
/// holds. Catches a drift of any byte of the four formats, a file written that the reference
/// does not have or a missing one (the bench file is not written), and a writer that puts a file
/// anywhere else.
#[gpui::test]
fn the_new_project_is_the_hand_reference(cx: &mut TestAppContext) {
    let ready = ready(cx, None);
    let files = match acceptance().compose(&ready) {
        Ok(files) => files,
        Err(refusal) => panic!("not composed: {refusal:?}"),
    };
    let composed: Vec<(&str, &[u8])> = files
        .files()
        .iter()
        .map(|(file, text)| (file.as_str(), text.as_bytes()))
        .collect();
    assert_eq!(composed, REFERENCE);
    assert_eq!(files.profile(), "board.dut.toml");
    assert_eq!(files.test(), "start.hbt");
    let scratch = Scratch::new("newprj-reference");
    let made = match create_new_project(scratch.root(), "newboard", &files) {
        Ok(made) => made,
        Err(refusal) => panic!("not made: {refusal:?}"),
    };
    let root = scratch.root().join("newboard");
    assert_eq!(made.root, root);
    assert_eq!(made.profile, root.join("board.dut.toml"));
    assert_eq!(made.test, root.join("start.hbt"));
    let mut expected: Vec<(String, Vec<u8>)> = REFERENCE
        .iter()
        .map(|(file, bytes)| ((*file).to_owned(), bytes.to_vec()))
        .collect();
    expected.sort();
    assert_eq!(files_under(&root), expected);
    assert_eq!(files_under(scratch.root()).len(), REFERENCE.len());
    scratch.finish();
}

/// The types a role chooses from are the registry's, each with what it declares, and those a new
/// project cannot use say why (FX-NEWPRJ criterion 3). Catches a list made from anything but the
/// declarations (a missing or extra type, a limit kind or safe position not in the file), the
/// type without a twin offered as usable (`raw@1`: its project could not be simulated), and a
/// project pack's type offered for the new folder that has no such pack.
#[gpui::test]
fn the_types_offered_are_the_registrys_with_why_one_cannot_be_chosen(cx: &mut TestAppContext) {
    let ready = ready(cx, None);
    let types = new_project_types(&ready);
    let ids: Vec<String> = types.iter().map(|t| t.id.to_string()).collect();
    assert_eq!(
        ids,
        [
            "can@1",
            "console@1",
            "debugger@1",
            "raw@1",
            "relay@1",
            "supply@1"
        ]
    );
    let of = |kind: &str| {
        types
            .iter()
            .find(|t| t.id.to_string() == kind)
            .unwrap_or_else(|| panic!("no {kind}"))
    };
    let words = |names: &[Name]| {
        names
            .iter()
            .map(|n| n.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&of("supply@1").limit_kinds), ["voltage", "current"]);
    assert_eq!(words(&of("debugger@1").limit_kinds), ["voltage"]);
    assert!(of("console@1").limit_kinds.is_empty());
    assert_eq!(words(&of("relay@1").safe_positions), ["open", "closed"]);
    assert_eq!(of("relay@1").safe_default, None);
    assert!(of("relay@1").needs_safe_position());
    assert_eq!(
        words(&of("debugger@1").safe_positions),
        ["leave", "halt", "disconnect"]
    );
    assert_eq!(of("debugger@1").safe_default, Some(name("leave")));
    assert!(!of("debugger@1").needs_safe_position());
    assert!(of("supply@1").safe_positions.is_empty());
    let refused: Vec<(&str, &LocalizedText)> = types
        .iter()
        .filter_map(|t| Some((t.id.name.as_str(), t.refused.as_ref()?)))
        .collect();
    assert_eq!(
        refused,
        [(
            "raw",
            &LocalizedText {
                english: "No simulation twin (the type declares twin = \"none\")".into(),
                korean: "시뮬레이션 쌍둥이 없음(타입이 twin = \"none\"을 선언함)".into(),
            }
        )]
    );
    // The demo project's own pack: its type is declared, and not a product pack's.
    let scratch = Scratch::new("newprj-demo-types");
    let demo = demo_project(&scratch);
    let ready = self::ready(cx, Some(&demo));
    let demo_type = new_project_types(&ready)
        .into_iter()
        .find(|t| t.id.to_string() == "demo.fan@1")
        .unwrap_or_else(|| panic!("the demo type is not in the registry"));
    assert_eq!(
        demo_type.refused,
        Some(LocalizedText {
            english: "Not a product pack: demo · a new project finds the product packs only".into(),
            korean: "제품 팩이 아님: demo · 새 프로젝트는 제품 팩만 찾음".into(),
        })
    );
    let refused = refusal(
        &NewProject {
            dut: name("fan_board"),
            roles: vec![role("fan", "demo.fan@1", None)],
            limits: vec![],
        },
        &ready,
    );
    assert_eq!(
        refused.korean,
        "demo.fan@1 · 쓸 수 없음(제품 팩이 아님: demo · 새 프로젝트는 제품 팩만 찾음)"
    );
    scratch.finish();
}

/// The start test sends each chosen role to the safe state its type declares and checks the
/// state's condition, the verb and the reading being the type's (judgment 2 of the brief): a
/// fixed state (`console`, `can`), a position the role names (`relay`), the default position
/// that sends nothing (`debugger`'s `leave`: no line, no `uses`) and a position that does
/// (`halt`). Catches a test that calls a role or a member the types do not declare, a value made
/// up for a role, and a test without a verdict line (refused with the reason). The safe position
/// is written in the profile as chosen.
#[gpui::test]
fn the_start_test_sends_each_role_to_its_declared_safe_state(cx: &mut TestAppContext) {
    let ready = ready(cx, None);
    let project = NewProject {
        dut: name("ecu"),
        roles: vec![
            role("uart", "console@1", None),
            role("ign", "relay@1", Some("closed")),
            role("probe", "debugger@1", None),
            role("bus", "can@1", None),
        ],
        limits: vec![],
    };
    let files = match project.compose(&ready) {
        Ok(files) => files,
        Err(refusal) => panic!("not composed: {refusal:?}"),
    };
    let text = |file: &str| {
        files
            .files()
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, text)| text.clone())
            .unwrap_or_else(|| panic!("no {file}"))
    };
    assert_eq!(
        text("start.hbt"),
        "uses console uart\nuses relay ign\nuses can bus\n\ntest Safe state\n  uart.close\n  \
         expect uart.state == closed\n  ign.close\n  expect ign.state == closed\n  bus.bus_off\n  \
         expect bus.state == off\n"
    );
    assert_eq!(
        text("ecu.dut.toml"),
        "schema = 1\nname = \"ecu\"\nsim = \"ecu.sim.toml\"\n\n[role.uart]\ntype = \"console\"\n\n\
         [role.ign]\ntype = \"relay\"\nsafe = \"closed\"\n\n[role.probe]\ntype = \"debugger\"\n\n\
         [role.bus]\ntype = \"can\"\n"
    );
    assert_eq!(
        text("hbstudio.toml"),
        "schema = 1\n\n[type]\nconsole = 1\nrelay = 1\ndebugger = 1\ncan = 1\n"
    );
    // The debugger alone at its default position: nothing to confirm.
    let alone = NewProject {
        dut: name("ecu"),
        roles: vec![role("probe", "debugger@1", None)],
        limits: vec![],
    };
    assert_eq!(
        refusal(&alone, &ready),
        LocalizedText {
            english: "No role has a safe state the start test can confirm".into(),
            korean: "시작 테스트가 확인할 안전 상태가 있는 역할이 없음".into(),
        }
    );
    let halted = NewProject {
        roles: vec![role("probe", "debugger@1", Some("halt"))],
        ..alone
    };
    let files = match halted.compose(&ready) {
        Ok(files) => files,
        Err(refusal) => panic!("not composed: {refusal:?}"),
    };
    assert_eq!(
        files.files()[3].1,
        "uses debugger probe\n\ntest Safe state\n  probe.halt\n  expect probe.state == halted\n"
    );
}

/// What the declarations do not hold is refused with the reason, and nothing is composed
/// (FX-NEWPRJ criterion 3): a type the registry does not declare, a type without a twin, a safe
/// position the type does not declare, a role of a type without a default position that names
/// none, a limit kind the type does not declare, a limit of no role, a value the profile's
/// decoder does not read, a minimum above the maximum, a role twice, no role. Catches a writer
/// that writes any of them into a profile the check or the run then refuses.
#[gpui::test]
fn the_writer_refuses_what_the_declarations_do_not_hold(cx: &mut TestAppContext) {
    let ready = ready(cx, None);
    let with = |roles: Vec<NewProjectRole>, limits: Vec<NewProjectLimit>| NewProject {
        dut: name("board"),
        roles,
        limits,
    };
    let cases: [(NewProject, &str); 10] = [
        (
            with(vec![role("main", "supply@2", None)], vec![]),
            "supply@2 · 레지스트리가 선언한 타입이 아님",
        ),
        (
            with(vec![role("link", "raw@1", None)], vec![]),
            "raw@1 · 쓸 수 없음(시뮬레이션 쌍둥이 없음(타입이 twin = \"none\"을 선언함))",
        ),
        (
            with(vec![role("ign", "relay@1", Some("half"))], vec![]),
            "역할 ign · 타입이 선언하지 않은 안전 위치 half",
        ),
        (
            with(vec![role("ign", "relay@1", None)], vec![]),
            "역할 ign · 안전 위치 필요: 타입 relay@1에 기본 위치가 없음",
        ),
        (
            with(
                vec![role("main", "supply@1", None)],
                vec![limit("main", "torque", None, "3 A")],
            ),
            "역할 main · 타입이 선언하지 않은 한계 종류 torque",
        ),
        (
            with(
                vec![role("main", "supply@1", None)],
                vec![limit("aux", "voltage", None, "3 V")],
            ),
            "aux의 한계 · 그런 역할이 없음",
        ),
        (
            with(
                vec![role("main", "supply@1", None)],
                vec![limit("main", "voltage", None, "16 Q")],
            ),
            "board.dut.toml · ",
        ),
        (
            with(
                vec![role("main", "supply@1", None)],
                vec![limit("main", "voltage", Some("20 V"), "16 V")],
            ),
            "board.dut.toml · ",
        ),
        (
            with(
                vec![
                    role("main", "supply@1", None),
                    role("main", "supply@1", None),
                ],
                vec![],
            ),
            "역할 main 중복",
        ),
        (with(vec![], vec![]), "역할 필요"),
    ];
    for (project, expected) in cases {
        let refused = refusal(&project, &ready);
        assert!(
            refused.korean.starts_with(expected),
            "{expected} · {refused:?}"
        );
        assert!(!refused.english.is_empty() && refused.english != refused.korean);
    }
}

/// The project's folder is `<folder>\<name>`, absent or empty; anything else is refused with the
/// reason and nothing is written (FX-NEWPRJ criterion 3 and judgment 3). Catches a writer that
/// writes into a folder that holds a file (or replaces it), that writes over a file at the
/// place, that takes a relative folder or a name that is no name, and a check that writes.
#[gpui::test]
fn the_place_is_an_absent_or_empty_folder(cx: &mut TestAppContext) {
    let ready = ready(cx, None);
    let files = match acceptance().compose(&ready) {
        Ok(files) => files,
        Err(refusal) => panic!("not composed: {refusal:?}"),
    };
    let scratch = Scratch::new("newprj-place");
    let folder = scratch.root().to_path_buf();
    let korean = |result: Result<PathBuf, LocalizedText>| match result {
        Ok(root) => panic!("accepted {}", root.display()),
        Err(refusal) => refusal.korean,
    };
    assert_eq!(
        korean(new_project_place(Path::new("relative"), "board")),
        "절대 폴더 경로 필요"
    );
    for bad in ["1board", "my-board", "", "a b"] {
        assert!(
            korean(new_project_place(&folder, bad)).starts_with("프로젝트 이름 형식이 아님"),
            "{bad}"
        );
    }
    assert_eq!(
        korean(new_project_place(&folder.join("missing"), "board")),
        format!("폴더 없음 · {}", folder.join("missing").display())
    );
    // A folder that holds a file: refused at the check and at the write, the file untouched.
    let held = scratch.write(&["held", "notes.txt"], b"EXAMPLE");
    assert_eq!(
        korean(new_project_place(&folder, "held")),
        format!("폴더가 비어 있지 않음 · {}", folder.join("held").display())
    );
    match create_new_project(&folder, "held", &files) {
        Ok(made) => panic!("written into a folder that holds a file: {made:?}"),
        Err(refusal) => assert!(refusal.korean.starts_with("폴더가 비어 있지 않음 · ")),
    }
    assert_eq!(
        files_under(&folder.join("held")),
        [("notes.txt".to_owned(), b"EXAMPLE".to_vec())]
    );
    assert_eq!(fs::read(&held).ok().as_deref(), Some(&b"EXAMPLE"[..]));
    // A file at the place.
    scratch.write(&["taken"], b"EXAMPLE");
    assert_eq!(
        korean(new_project_place(&folder, "taken")),
        format!("폴더가 아님 · {}", folder.join("taken").display())
    );
    // An empty folder that is there, and an absent one: the same place, nothing written.
    if let Err(failure) = fs::create_dir(folder.join("empty")) {
        panic!("making the empty folder failed: {failure}");
    }
    assert_eq!(
        new_project_place(&folder, "empty"),
        Ok(folder.join("empty"))
    );
    assert_eq!(
        new_project_place(&folder, "absent"),
        Ok(folder.join("absent"))
    );
    assert!(!folder.join("absent").exists());
    assert!(files_under(&folder.join("empty")).is_empty());
    match create_new_project(&folder, "empty", &files) {
        Ok(made) => assert_eq!(made.root, folder.join("empty")),
        Err(refusal) => panic!("not made in the empty folder: {refusal:?}"),
    }
    assert_eq!(files_under(&folder.join("empty")).len(), REFERENCE.len());
    scratch.finish();
}
