//! FX-CLEAN (FR judgment 96 on the FX-UI3 request 2): the id of the project check
//! `hbstudio.problems.check_project` is written once in the assembly's source, in its command
//! table (`src/commands_prj.rs`); the palette's availability check (`assembly_register.rs`) and
//! the command's work (`assembly_problems.rs`) name it from there.

use std::path::{Path, PathBuf};

/// The text of every `.rs` file under `dir`, outside its `fixtures` folders (the tests' hand
/// copies, such as the key policy table of package KEY-G1, are not product source).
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

/// The product source of `hbstudio` holds the literal `"hbstudio.problems.check_project"` once,
/// in `commands_prj.rs`, and the palette's availability check names the table's constant.
/// Catches the second copy of before FX-CLEAN (`assembly_register.rs`'s `CHECK_PROJECT`), which a
/// change of the id in one place would have left behind with the command checked off or on by
/// another id.
#[test]
fn the_project_checks_id_is_written_once() {
    let mut texts = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut texts,
    );
    let literal = "\"hbstudio.problems.check_project\"";
    let holders: Vec<String> = texts
        .iter()
        .flat_map(|(path, text)| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            std::iter::repeat_n(name, text.matches(literal).count())
        })
        .collect();
    assert_eq!(holders, ["commands_prj.rs"]);
    let register = texts
        .iter()
        .find(|(path, _)| path.ends_with("assembly_register.rs"))
        .map(|(_, text)| text.as_str())
        .unwrap_or_else(|| panic!("no assembly_register.rs"));
    assert!(
        register.contains("COMMAND_PROBLEMS_CHECK_PROJECT"),
        "the availability check does not name the table's id"
    );
}
