//! The installed example is embedded in the application. Materialise a new project
//! in the selected directory. Existing project files are never replaced.
use hbs_schema::language::LocalizedText;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub struct ExampleProject {
    pub root: PathBuf,
    pub document: PathBuf,
    pub profile: PathBuf,
}

/// The folder the example is made in, under the folder the user chose.
const EXAMPLE_FOLDER: &str = "hbstudio-example";

/// The files of the example, in the order they are written. The last keeps the run records
/// and their input copies out of git (design 7, FR-FNB-26).
const EXAMPLE_FILES: [(&str, &[u8]); 5] = [
    (
        "hbstudio.toml",
        include_bytes!("../../../templates/welcome/hbstudio.toml"),
    ),
    (
        "board.dut.toml",
        include_bytes!("../../../templates/welcome/board.dut.toml"),
    ),
    (
        "board.sim.toml",
        include_bytes!("../../../templates/welcome/board.sim.toml"),
    ),
    (
        "welcome.hbt",
        include_bytes!("../../../templates/welcome/welcome.hbt"),
    ),
    (".gitignore", EXAMPLE_GITIGNORE),
];

/// The one line of the example's `.gitignore`: the run folder of design 7
/// (`.hbstudio\runs\`), written with `/` as git reads it.
const EXAMPLE_GITIGNORE: &[u8] = b".hbstudio/runs/\n";

/// Why the example was not made, in both screen languages. A system cause is the system's text
/// after the path, in either language.
///
/// The example is made whole or not at all (FR-ALL-19): when a file cannot be written, the
/// files this call wrote and its folder are removed again, so the same parent can be chosen
/// again once the cause is gone, and no half-made project carries the example's name. A
/// removal that fails too is named after the first cause (`남은 폴더 {path}: {원인}`): that
/// folder is left and the user sees it.
pub fn create_welcome_example(parent: &Path) -> Result<ExampleProject, LocalizedText> {
    create_example(parent, &EXAMPLE_FILES, &mut write_new)
}

/// `create_welcome_example` with the files and the way one file is written given, so a test
/// can make a write fail.
fn create_example(
    parent: &Path,
    files: &[(&str, &[u8])],
    write: &mut dyn FnMut(&Path, &[u8]) -> io::Result<()>,
) -> Result<ExampleProject, LocalizedText> {
    if !parent.is_absolute() {
        return Err(LocalizedText {
            english: "An absolute folder path is required".into(),
            korean: "절대 폴더 경로 필요".into(),
        });
    }
    let root = parent.join(EXAMPLE_FOLDER);
    fs::create_dir(&root).map_err(|e| format!("{} · {e}", root.display()))?;
    let mut written = Vec::new();
    for (name, bytes) in files {
        let path = root.join(name);
        if let Err(error) = write(&path, bytes) {
            let cause = format!("{} · {error}", path.display());
            return Err(match remove_made(&root, &written) {
                Ok(()) => LocalizedText::same(cause),
                Err(left) => hbs_schema::human_text!(
                    "{cause} · Remaining folder {}: {left}",
                    "{cause} · 남은 폴더 {}: {left}",
                    root.display()
                ),
            });
        }
        written.push(path);
    }
    Ok(ExampleProject {
        document: root.join("welcome.hbt"),
        profile: root.join("board.dut.toml"),
        root,
    })
}

/// Writes `bytes` to a new file at `path` and syncs it. A file this made and could not fill is
/// removed again; when that removal fails, the folder removal after it fails and says so.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create_new(path)?;
    let filled = file.write_all(bytes).and_then(|()| file.sync_all());
    if filled.is_err() {
        drop(file);
        // A file that stays is reported by the folder removal after this.
        let _ = fs::remove_file(path);
    }
    filled
}

/// Removes the files `written` and then the folder `root`, which this call made. The folder is
/// removed only when it is empty, so nothing another program put there goes with it.
fn remove_made(root: &Path, written: &[PathBuf]) -> io::Result<()> {
    for path in written {
        fs::remove_file(path)?;
    }
    fs::remove_dir(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [(&str, &[u8]); 3] = [("a.toml", b"a"), ("b.toml", b"b"), ("c.hbt", b"c")];

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = match fs::read_dir(folder) {
            Ok(entries) => entries
                .map(|entry| match entry {
                    Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                    Err(error) => panic!("listing failed: {error}"),
                })
                .collect(),
            Err(error) => panic!("listing {} failed: {error}", folder.display()),
        };
        names.sort();
        names
    }

    /// Catches a failed write that leaves the half-made folder under the example's name, so
    /// that the next try is refused as "already exists" (FR-ALL-19, FR-UXA-38 (a)).
    #[test]
    fn a_failed_write_leaves_nothing_and_the_same_parent_works_again() {
        let parent = hbs_testkit::scratch_dir("example-failed-write");
        let mut fail_third = |path: &Path, bytes: &[u8]| {
            if path.ends_with("c.hbt") {
                Err(io::Error::other("EXAMPLE disk full"))
            } else {
                write_new(path, bytes)
            }
        };
        let Err(error) = create_example(&parent, &FILES, &mut fail_third) else {
            panic!("the failed write was not reported");
        };
        assert!(
            error.english.ends_with("c.hbt · EXAMPLE disk full"),
            "{error:?}"
        );
        assert_eq!(error.english, error.korean);
        assert!(names(&parent).is_empty());
        let made = match create_example(&parent, &FILES, &mut write_new) {
            Ok(made) => made,
            Err(error) => panic!("the second try failed: {error:?}"),
        };
        assert_eq!(made.root, parent.join(EXAMPLE_FOLDER));
        assert_eq!(names(&made.root), ["a.toml", "b.toml", "c.hbt"]);
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }

    /// FR-FNB-26: catches an example whose run records git would take in. The example made
    /// has a `.gitignore` of the one line `.hbstudio/runs/`, beside its four files. Before
    /// FX-UI1b it had only the four files.
    #[test]
    fn the_example_keeps_its_run_records_out_of_git() {
        let parent = hbs_testkit::scratch_dir("example-gitignore");
        let made = match create_welcome_example(&parent) {
            Ok(made) => made,
            Err(error) => panic!("the example was not made: {error:?}"),
        };
        assert_eq!(
            names(&made.root),
            [
                ".gitignore",
                "board.dut.toml",
                "board.sim.toml",
                "hbstudio.toml",
                "welcome.hbt"
            ]
        );
        match fs::read(made.root.join(".gitignore")) {
            Ok(bytes) => assert_eq!(bytes, b".hbstudio/runs/\n"),
            Err(error) => panic!("reading .gitignore failed: {error}"),
        }
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }

    /// Catches a removal that fails silently after a failed write: the folder that stays is
    /// named after the first cause, in both languages (FR-ALL-19).
    #[test]
    fn a_folder_that_cannot_be_removed_is_named_with_the_first_cause() {
        let parent = hbs_testkit::scratch_dir("example-left-folder");
        let mut stray_then_fail = |path: &Path, bytes: &[u8]| {
            if path.ends_with("b.toml") {
                // A file this call did not write keeps the folder from being removed.
                write_new(&path.with_file_name("stray.txt"), b"x")?;
                Err(io::Error::other("EXAMPLE refused"))
            } else {
                write_new(path, bytes)
            }
        };
        let Err(error) = create_example(&parent, &FILES, &mut stray_then_fail) else {
            panic!("the failed write was not reported");
        };
        let root = parent.join(EXAMPLE_FOLDER);
        let cause = "b.toml · EXAMPLE refused";
        assert!(
            error
                .korean
                .contains(&format!("{cause} · 남은 폴더 {}: ", root.display())),
            "{error:?}"
        );
        assert!(
            error
                .english
                .contains(&format!("{cause} · Remaining folder {}: ", root.display())),
            "{error:?}"
        );
        // The file this call wrote is gone; the stray one stays with its folder.
        assert_eq!(names(&root), ["stray.txt"]);
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }
}
