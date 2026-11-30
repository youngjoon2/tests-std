//! FX-NEWPRJ fix round 1 (F1): the palette's `프로젝트: 새 프로젝트` opens the wizard the way the
//! welcome page's button does, is off with the button's reason while a bench is connected, and
//! its id is written once in the assembly's source.

use std::path::{Path, PathBuf};

use gpui::TestAppContext;
use hbs_shell::{OneLine, ShellError};
use hbs_view_dut::NewProjectField;

use super::steps::{connect, launch};
use super::{Wizards, overlay};
use crate::scenario as editor;
use crate::support::ScratchApp;

/// The id the palette runs the command by (`assembly_commands.rs`'s `newprj`).
const ID: &str = "hbstudio.project.new_project";

/// The palette's command runs what the button runs: the system folder window, and with the
/// folder chosen the wizard's dialog with that folder in its field; while a bench is connected
/// it is listed off with the welcome page's reason and does not run. Catches a palette without
/// the command (the person who closed the welcome page or opened a project has no way to the
/// wizard), a command that opens the wizard without the folder window or under a bench
/// connection, and a reason other than the button's.
#[gpui::test]
fn the_palettes_new_project_opens_the_wizard_and_is_off_while_a_bench_is_connected(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-newprj-palette");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let folder = scratch.root().join("projects");
    std::fs::create_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut h = launch(cx, &scratch);
    let wizards = Wizards::watch(&mut h);
    editor::run_title(&mut h, "프로젝트: 새 프로젝트");
    h.settle();
    assert!(
        h.cx.did_prompt_for_paths(),
        "the palette asked for no folder"
    );
    assert_eq!(wizards.count(), 0, "a wizard before the folder was chosen");
    let chosen = folder.clone();
    h.cx.simulate_path_prompt_response(move |_| Some(vec![chosen]));
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.new_project"));
    let wizard = wizards.last();
    let typed = h.cx.read(|cx| {
        wizard
            .read(cx)
            .input(NewProjectField::Folder)
            .read(cx)
            .value()
            .to_owned()
    });
    assert_eq!(typed, folder.display().to_string());
    let mut main = h.main_window();
    main.key("escape");
    drop(main);
    h.settle();
    assert_eq!(overlay(&h), None);
    // Under a bench connection the command is off with the button's reason.
    let peer = connect(&mut h);
    let shell = editor::shell(&h);
    let ran = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(ID, w, cx)));
    assert_eq!(
        ran,
        Err(ShellError::Unavailable {
            id: ID.into(),
            reason: OneLine::new("벤치 연결 또는 실행 중").unwrap()
        })
    );
    let mut main = h.main_window();
    main.draw();
    assert!(
        main.cx
            .debug_bounds("welcome-action-3-unavailable:쓸 수 없음(벤치 연결 또는 실행 중)")
            .is_some()
    );
    drop(main);
    assert_eq!(wizards.count(), 1);
    drop(peer);
    drop(h);
    scratch.finish();
}

/// Product Rust sources. Handwritten fixtures independently specify the expected command IDs.
fn sources(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "fixtures") {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            out.push((path, text));
        }
    }
}

/// FX-CLEAN's rule for the new command: the product source of `hbstudio` holds the literal
/// `"hbstudio.project.new_project"` once, in `assembly_commands.rs`'s table, and the palette's
/// availability check names the table's constant. Catches a second copy of the id, which a
/// change in one place would leave behind with the command checked off or on by another id.
#[test]
fn the_new_project_commands_id_is_written_once() {
    let mut texts = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut texts,
    );
    let literal = format!("\"{ID}\"");
    let holders: Vec<String> = texts
        .iter()
        .flat_map(|(path, text)| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            std::iter::repeat_n(name, text.matches(literal.as_str()).count())
        })
        .collect();
    assert_eq!(holders, ["assembly_commands.rs"]);
    let register = texts
        .iter()
        .find(|(path, _)| path.ends_with("assembly_register.rs"))
        .map(|(_, text)| text.as_str())
        .unwrap_or_else(|| panic!("no assembly_register.rs"));
    assert!(
        register.contains("newprj::COMMAND_NEW_PROJECT"),
        "the availability check does not name the table's id"
    );
}
