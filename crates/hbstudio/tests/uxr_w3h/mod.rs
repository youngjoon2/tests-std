//! Package UXR-W3H (contract change UXR-C4, ADR 0072 decision 1, `ux.md` 2.3; ACC-7.41,
//! ACC-7.42) in the app: the bench setup wizard on the shell's dialog layer, its driver step's
//! [Place in project] through the pack manager's request to an engine (the replay peer
//! `template.peer`, no real engine, no device), its [Allow…] through the pack manager's own
//! flow (inspection, the typed pack id, the confirmation), the close question in the shell,
//! and the palette's `벤치: 장비 더하기…`. The wizard's steps and files are tested in
//! `hbs_view_bench`'s `tests/setup`; the engine's placing in `hbs_cli`.

use crate::scenario::{self as editor, run_title};
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_station::{PackOperation, SessionState, StationEvent};
use hbs_ui::UiLanguage;
use hbs_view_bench::{BenchSetupWizard, SetupField, SetupStep, SetupWizardEvent};
use hbs_view_packs::{PackConfirmation, fixtures as form};
use hbs_workspace::{PackPlaceInputs, StoreRoot};
use hbstudio::{AppInputs, EnginePlace};
use std::{fs, path::Path, sync::Arc, time::Duration};

const SCRIPT: &str = include_str!("template.peer");

/// The overlay's dialog or prompt id, or what else it shows.
fn overlay(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(ShellOverlay::Dialog { id }) => Some(format!("dialog {}", id.as_str())),
        Some(ShellOverlay::Prompt { id }) => Some(format!("prompt {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

/// The scratch install: the product packs, the app folder's template `scpi_supply`, and the
/// replay peer in the place of `hbs.exe` with `script`. Returns the inputs and the peer's path.
fn install(scratch: &ScratchApp, script: &str) -> (AppInputs, std::path::PathBuf) {
    let install = scratch.root().join("install");
    crate::support::engine::copy_folder(
        &hbs_workspace::fixtures::product_place(),
        &install.join("packs"),
    )
    .unwrap();
    let templates = install.join("templates");
    for (name, bytes) in [
        (
            "pack.toml",
            include_bytes!("../../../../templates/scpi_supply/pack.toml").as_slice(),
        ),
        (
            "supply.driver.toml",
            include_bytes!("../../../../templates/scpi_supply/supply.driver.toml").as_slice(),
        ),
    ] {
        scratch.write(&templates.join("scpi_supply").join(name), bytes);
    }
    let program = install.join("hbs.exe");
    fs::copy(
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs-peer.exe"),
        &program,
    )
    .unwrap();
    fs::write(hbs_testkit::peer::script_path(&program), script).unwrap();
    let user = scratch.root().join("user-packs");
    fs::create_dir_all(&user).unwrap();
    let places = PackPlaceInputs::new(Arc::from(install.join("packs").as_path()))
        .with_user(Arc::from(user.as_path()))
        .with_trust_root(StoreRoot::new(scratch.root().join("station")))
        .with_templates(Arc::from(templates.as_path()));
    let inputs = scratch
        .inputs()
        .with_pack_places(places)
        .with_engine(EnginePlace::new(program.clone()).unwrap());
    (inputs, program)
}

/// The `pack.manage` lines the engine received so far.
fn pack_requests(program: &Path) -> Vec<String> {
    fs::read_to_string(hbs_testkit::peer::journal_path(program))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .map(str::to_owned)
        .collect()
}

fn type_in(h: &mut AppHarness, wizard: &Entity<BenchSetupWizard>, field: SetupField, text: &str) {
    let input = h.read(|_, cx| wizard.read(cx).input(field));
    h.main_window()
        .update(|w, cx| input.update(cx, |i, cx| i.set_value(text, w, cx)))
        .unwrap();
    h.settle();
}

fn next(h: &mut AppHarness, wizard: &Entity<BenchSetupWizard>) {
    h.main_window()
        .update(|w, cx| wizard.update(cx, |s, cx| s.next(w, cx)));
    h.settle();
}

fn rows(
    h: &AppHarness,
    wizard: &Entity<BenchSetupWizard>,
) -> Vec<(String, String, Option<&'static str>)> {
    h.read(|_, cx| wizard.read(cx).driver_rows(UiLanguage::Korean))
}

/// ACC-7.41 through the assembly: a type no driver implements (std's `supply@1`) lists the app
/// folder's template; [Place in project] sends `pack.manage` `template` with the template folder
/// and the project and shows the answer on the row: a refused place first (nothing written by
/// the app), then the placed pack's state. The placed pack's [Allow…] takes the wizard off the
/// dialog layer and opens the pack manager's flow: the folder inspected, the id field waiting.
/// No allow goes to the engine until the person typed the pack id and confirmed in the shell's
/// question; then the wizard comes back on its driver step. Catches a template request sent
/// without the person's press or to another folder, an allow sent before the typed id or the
/// confirmation, an answer not shown on the row, and a wizard lost or reset by the allow flow.
#[gpui::test]
async fn the_driver_steps_template_is_placed_and_allowed_through_the_pack_manager(
    cx: &mut TestAppContext,
) {
    if hbs_testkit::supervise(
        "uxr_w3h::the_driver_steps_template_is_placed_and_allowed_through_the_pack_manager",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(30),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("uxr-w3h-template");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.project_path("hbstudio.toml"),
        b"schema = 1\n\n[type]\nsupply = 1\n",
    );
    let placed = scratch.project_path(".hbstudio/packs/example.scpi_supply");
    // A path in the form of a JSON string's text.
    let json = |path: &Path| path.display().to_string().replace('\\', "\\\\");
    let escaped = json(&placed);
    let template = scratch
        .root()
        .join("install")
        .join("templates")
        .join("scpi_supply");
    let script = SCRIPT
        .replace("@PLACED@", &escaped)
        .replace("@TEMPLATE@", &json(&template))
        .replace("@PROJECT@", &json(scratch.project_root()));
    // The `pack.manage` requests the app must send, in order: the script's request lines.
    let expected: Vec<String> = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .filter(|l| l.contains(hbs_station::ControlMethod::ManagePack.as_str()))
        .map(str::to_owned)
        .collect();
    assert_eq!(expected.len(), 5);
    let (inputs, program) = install(&scratch, &script);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    run_title(&mut h, "벤치: 벤치 설정");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    let wizard = h.read(|a, _| a.setup_wizard().unwrap());
    type_in(&mut h, &wizard, SetupField::Type, "supply@1");
    next(&mut h, &wizard);
    assert_eq!(h.read(|_, cx| wizard.read(cx).step()), SetupStep::Driver);
    let label = "example.scpi_supply · example.scpi_supply · tcp".to_owned();
    assert_eq!(
        rows(&h, &wizard),
        [(label.clone(), "실린 템플릿".to_owned(), Some("place"))]
    );
    assert!(
        pack_requests(&program).is_empty(),
        "nothing asked before the press"
    );

    // [Place in project]: refused by the engine (the place is taken), said on the row.
    wizard.update(&mut h.cx, |w, cx| w.press_row(0, cx));
    wizard
        .condition::<SetupWizardEvent>(&h.cx, |w, _| {
            w.driver_rows(UiLanguage::Korean)
                .first()
                .is_some_and(|r| r.1.starts_with("팩 작업 실패 · "))
        })
        .await;
    h.settle();
    assert_eq!(
        rows(&h, &wizard),
        [(
            label.clone(),
            format!(
                "팩 작업 실패 · 코드 106 · 요청이 올바르지 않음 · 엔진 원문: bench_request_refused · 이유 · {}: 프로젝트 팩 자리에 이미 있음",
                placed.display()
            ),
            Some("place")
        )]
    );
    assert!(!placed.exists());
    assert_eq!(pack_requests(&program), expected[..1]);

    // Again: placed. The engine wrote the folder (here the test, as the engine does).
    wizard.update(&mut h.cx, |w, cx| w.press_row(0, cx));
    wizard
        .condition::<SetupWizardEvent>(&h.cx, |w, _| {
            w.driver_rows(UiLanguage::Korean)
                .first()
                .is_some_and(|r| r.1 == "허용 안 됨")
        })
        .await;
    fs::create_dir_all(&placed).unwrap();
    for name in ["pack.toml", "supply.driver.toml"] {
        fs::copy(template.join(name), placed.join(name)).unwrap();
    }
    let registries = h.read(|a, _| a.models().registries().unwrap().clone());
    registries.update(&mut h.cx, |r, cx| r.reload(cx));
    wizard
        .condition::<SetupWizardEvent>(&h.cx, |w, _| {
            w.driver_rows(UiLanguage::Korean)
                .first()
                .is_some_and(|r| r.2 == Some("allow"))
        })
        .await;
    h.settle();
    assert_eq!(h.read(|_, cx| wizard.read(cx).step()), SetupStep::Driver);
    assert_eq!(
        rows(&h, &wizard),
        [(
            "example.scpi_supply · example.scpi_supply".to_owned(),
            "허용 안 됨".to_owned(),
            Some("allow")
        )]
    );

    // [Allow…]: the pack manager's flow, the wizard waiting off the dialog layer.
    let packs = h.read(|a, _| a.packs_panel().unwrap());
    wizard.update(&mut h.cx, |w, cx| w.press_row(0, cx));
    let asked = "허용하려면 팩 id를 그대로 입력: example.scpi_supply";
    packs
        .condition::<PackConfirmation>(&h.cx, |p, cx| {
            form::message(p, cx).is_some_and(|m| m.as_ref() == asked)
        })
        .await;
    h.settle();
    assert_eq!(overlay(&h), None);
    assert_eq!(pack_requests(&program), expected[..3]);
    // The person types the id; [Allow] asks the shell's question. Nothing is sent yet.
    let mut main = h.main_window();
    main.update(|w, cx| packs.update(cx, |p, cx| form::identity(p, "example.scpi_supply", w, cx)));
    drop(main);
    h.settle();
    h.cx.update(|cx| packs.update(cx, |p, cx| form::activate(p, PackOperation::Enable, cx)));
    h.settle();
    assert!(
        overlay(&h).is_some_and(|o| o.starts_with("prompt hbstudio.pack.")),
        "{:?}",
        overlay(&h)
    );
    assert_eq!(pack_requests(&program), expected[..3]);
    // Confirmed: the allow goes, and the wizard is back on its driver step.
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    assert_eq!(h.read(|_, cx| wizard.read(cx).step()), SetupStep::Driver);
    packs
        .condition::<PackConfirmation>(&h.cx, |p, _| {
            form::report(p).is_some_and(|r| {
                r.state == hbs_station::Known::Known(hbs_station::ReportState::Enabled)
            })
        })
        .await;
    // The allow, then the panel's reading of the allowed folder again.
    assert_eq!(pack_requests(&program), expected);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    station
        .condition::<StationEvent>(&h.cx, |s, _| {
            matches!(s.snapshot().session, SessionState::Ended(_))
        })
        .await;
    drop(h);
    scratch.finish();
}

/// ACC-7.42 and `ux.md` 2.3 through the assembly: a wizard with a typed value asks the shell's
/// close question ([Cancel] first and on Escape); [Cancel] brings the wizard back as it was, and
/// [Close] closes it. `벤치: 장비 더하기…` is off with its reason while no bench and DUT profile
/// are chosen. Catches a close that discards without asking, a question whose first answer
/// discards, a wizard lost by the question, and the add command on without its files.
#[gpui::test]
fn the_close_question_is_the_shells_and_the_add_command_needs_the_chosen_files(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-w3h-close");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.project_path("hbstudio.toml"),
        b"schema = 1\n\n[type]\nsupply = 1\n",
    );
    let inputs = scratch
        .inputs()
        .with_pack_places(PackPlaceInputs::new(Arc::from(
            hbs_workspace::fixtures::product_place().as_path(),
        )));
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "벤치: 장비 더하기…").as_deref(),
        Some("쓸 수 없음(벤치 파일과 DUT 프로필을 먼저 고르세요)")
    );
    run_title(&mut h, "벤치: 벤치 설정");
    h.settle();
    let wizard = h.read(|a, _| a.setup_wizard().unwrap());
    type_in(&mut h, &wizard, SetupField::Type, "supply@1");
    wizard.update(&mut h.cx, |w, cx| w.request_close(cx));
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("prompt hbstudio.setup.close"));
    let spec = h.cx.read(|cx| {
        editor::shell(&h)
            .read(cx)
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .clone()
    });
    assert_eq!((spec.initial(), spec.cancel()), (0, 0));
    // Escape: [Cancel]; the wizard is back with what was typed.
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    assert_eq!(
        h.read(|_, cx| wizard
            .read(cx)
            .input(SetupField::Type)
            .read(cx)
            .value()
            .to_owned()),
        "supply@1"
    );
    // [Close]: gone.
    wizard.update(&mut h.cx, |w, cx| w.request_close(cx));
    h.settle();
    editor::press(&mut h, "right");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(overlay(&h), None);
    assert!(h.read(|a, _| a.setup_wizard()).is_none());
    // The bench and DUT profile chosen: `벤치: 장비 더하기…` opens the wizard's add branch over
    // them; it writes nothing by opening.
    let dut = scratch.project_path("board.dut.toml");
    let bench = scratch.project_path("desk.bench.toml");
    scratch.write(
        &dut,
        include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/board.dut.toml"),
    );
    scratch.write(
        &bench,
        include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/desk.bench.toml"),
    );
    let context = h.read(|a, _| a.models().context().clone());
    context.update(&mut h.cx, |c, cx| {
        c.set(
            Some(Arc::from(dut.as_path())),
            Some(Arc::from(bench.as_path())),
            Some(hbs_workspace::Target::Bench),
            cx,
        )
    });
    h.settle();
    assert_eq!(
        crate::fx_ui3::palette::reason(&mut h, "벤치: 장비 더하기…"),
        None
    );
    run_title(&mut h, "벤치: 장비 더하기…");
    h.settle();
    assert_eq!(
        overlay(&h).as_deref(),
        Some("dialog hbstudio.setup"),
        "{:?}",
        h.status().message
    );
    let wizard = h.read(|a, _| a.setup_wizard().unwrap());
    assert_eq!(
        h.read(|_, cx| wizard.read(cx).mode().clone()),
        hbs_view_bench::SetupMode::Add {
            dut: Arc::from(dut.as_path()),
            bench: Arc::from(bench.as_path()),
        }
    );
    assert_eq!(
        fs::read(&bench).unwrap(),
        include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/desk.bench.toml")
    );
    drop(h);
    scratch.finish();
}

/// Fix round 1 (F1, F2, F4) through the assembly, with the wizard's events as its buttons send
/// them. [Run preflight] while the saved bench is not the chosen one starts nothing and says
/// why, the wizard staying. [Choose as bench] chooses the DUT profile and the bench file in one
/// change (both, never one) and the wizard comes back with its preflight then of that bench. A
/// wizard waiting off the layer (behind the pack manager) is not replaced by the add branch: it
/// comes back, the same one with its values, and the notice says to close it first. Catches a
/// preflight of another bench, a choice that changes one file of the two, and a wizard
/// discarded without its close question.
#[gpui::test]
fn the_end_screen_checks_only_the_saved_bench_and_a_waiting_wizard_is_kept(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-w3h-end");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.project_path("hbstudio.toml"),
        b"schema = 1\n\n[type]\nsupply = 1\n",
    );
    let inputs = scratch
        .inputs()
        .with_pack_places(PackPlaceInputs::new(Arc::from(
            hbs_workspace::fixtures::product_place().as_path(),
        )));
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let dut = scratch.project_path("board.dut.toml");
    let bench = scratch.project_path("desk.bench.toml");
    let other = scratch.project_path("other.bench.toml");
    for path in [&dut, &bench, &other] {
        scratch.write(
            path,
            include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/desk.bench.toml"),
        );
    }
    let context = h.read(|a, _| a.models().context().clone());
    context.update(&mut h.cx, |c, cx| {
        c.set(
            Some(Arc::from(dut.as_path())),
            Some(Arc::from(other.as_path())),
            Some(hbs_workspace::Target::Bench),
            cx,
        )
    });
    h.settle();
    run_title(&mut h, "벤치: 벤치 설정");
    h.settle();
    let wizard = h.read(|a, _| a.setup_wizard().unwrap());
    // [Run preflight] while the saved bench is not chosen (here nothing was saved): nothing.
    wizard.update(&mut h.cx, |_, cx| cx.emit(SetupWizardEvent::Preflight));
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    let notice = h
        .status()
        .message
        .map(|m| m.tooltip.to_string())
        .unwrap_or_default();
    assert!(notice.contains("저장한 벤치를 고르지 않음"), "{notice}");
    // [Choose as bench]: both files in one change; the wizard back, knowing the choice.
    wizard.update(&mut h.cx, |_, cx| {
        cx.emit(SetupWizardEvent::ChooseBench {
            dut: dut.clone(),
            bench: bench.clone(),
        })
    });
    h.settle();
    let chosen = h.read(|_, cx| context.read(cx).snapshot());
    assert_eq!(chosen.dut.as_deref(), Some(dut.as_path()));
    assert_eq!(chosen.bench.as_deref(), Some(bench.as_path()));
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    // The wizard waits behind the pack manager with a typed value; the add branch's command
    // brings it back instead of a new one.
    type_in(&mut h, &wizard, SetupField::Type, "supply@1");
    wizard.update(&mut h.cx, |_, cx| {
        cx.emit(SetupWizardEvent::OpenPackManager { pack: None })
    });
    h.settle();
    assert_eq!(overlay(&h), None);
    run_title(&mut h, "벤치: 장비 더하기…");
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    let back = h.read(|a, _| a.setup_wizard().unwrap());
    assert_eq!(back.entity_id(), wizard.entity_id());
    assert_eq!(
        h.read(|_, cx| back
            .read(cx)
            .input(SetupField::Type)
            .read(cx)
            .value()
            .to_owned()),
        "supply@1"
    );
    let notice = h
        .status()
        .message
        .map(|m| m.tooltip.to_string())
        .unwrap_or_default();
    assert!(
        notice.contains("열려 있는 벤치 설정을 먼저 닫아야 함"),
        "{notice}"
    );
    drop(h);
    scratch.finish();
}
