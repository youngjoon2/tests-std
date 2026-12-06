//! The installed example is embedded in the application. Materialise a new project
//! in the selected directory. Existing project files are never replaced.
use crate::made::{self, Made};
use hbs_schema::language::LocalizedText;
use std::{
    fs,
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

/// The lines of the example's `.gitignore`: the run folder of design 7 (`.hbstudio\runs\`),
/// written with `/` as git reads it, and the local layers of the benches (ADR 0057).
const EXAMPLE_GITIGNORE: &[u8] = b".hbstudio/runs/\n*.bench.local.toml\n";

/// Why the example was not made, in both screen languages. A system cause is the system's text
/// after the path, in either language.
///
/// The example is made whole or not at all (FR-ALL-19): when a file cannot be written, the
/// files this call made and its folder are removed again, so the same parent can be chosen
/// again once the cause is gone, and no half-made project carries the example's name. Each
/// file is held while the example is made and a rollback removes exactly the files this call
/// made (BB-X-5, `made`). What could not be removed is named after the first cause
/// (`남은 파일 {경로}: {원인}`, `남은 폴더 {경로}: {원인}`): it is left and the user sees it.
pub fn create_welcome_example(parent: &Path) -> Result<ExampleProject, LocalizedText> {
    create_example(parent, &EXAMPLE_FILES, &mut |_, file, bytes| {
        made::fill(file, bytes)
    })
}

/// `create_welcome_example` with the files and the way one made file is filled given, so a
/// test can make a write fail (and act as another writer meanwhile).
fn create_example(
    parent: &Path,
    files: &[(&str, &[u8])],
    fill: &mut made::Fill<'_>,
) -> Result<ExampleProject, LocalizedText> {
    if !parent.is_absolute() {
        return Err(LocalizedText {
            english: "An absolute folder path is required".into(),
            korean: "절대 폴더 경로 필요".into(),
        });
    }
    let root = parent.join(EXAMPLE_FOLDER);
    fs::create_dir(&root).map_err(|e| system_cause(&root, &e))?;
    let mut made = Made::new();
    for (name, bytes) in files {
        let path = root.join(name);
        if let Err(error) = made.create(&path, |handle| fill(&path, handle, bytes)) {
            let cause = system_cause(&path, &error);
            let left = made.remove();
            // The folder is removed only when it is empty, so nothing another program put
            // there goes with it.
            let folder = fs::remove_dir(&root).err();
            return Err(made::failure(
                cause,
                &left,
                folder.as_ref().map(|e| (root.as_path(), e)),
            ));
        }
    }
    Ok(ExampleProject {
        document: root.join("welcome.hbt"),
        profile: root.join("board.dut.toml"),
        root,
    })
}

/// `{path} · {cause}` in both languages: the cause is the system's text, or `시스템의 글 없음`
/// for an error no system gave (`ux.md` 1, judgment J85).
fn system_cause(path: &Path, error: &std::io::Error) -> LocalizedText {
    let failure = crate::disk::io_failure(error);
    LocalizedText::render(|lang| {
        format!(
            "{} · {}",
            path.display(),
            crate::document_words::system_text_in(lang, &failure)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs::File, io};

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

    fn fill(_: &Path, file: &mut File, bytes: &[u8]) -> io::Result<()> {
        made::fill(file, bytes)
    }

    /// A write the system refuses as a full disk (`ERROR_DISK_FULL`): its text is the cause the
    /// words show; an error no system gave would show `시스템의 글 없음` (judgment J85).
    fn disk_full() -> io::Error {
        io::Error::from_raw_os_error(112)
    }

    /// Catches a failed write that leaves the half-made folder under the example's name, so
    /// that the next try is refused as "already exists" (FR-ALL-19, FR-UXA-38 (a)).
    #[test]
    fn a_failed_write_leaves_nothing_and_the_same_parent_works_again() {
        let parent = hbs_testkit::scratch_dir("example-failed-write");
        let mut fail_third = |path: &Path, file: &mut File, bytes: &[u8]| {
            if path.ends_with("c.hbt") {
                Err(disk_full())
            } else {
                made::fill(file, bytes)
            }
        };
        let Err(error) = create_example(&parent, &FILES, &mut fail_third) else {
            panic!("the failed write was not reported");
        };
        // The system's text stands after the OS raw marker of each language (UXR-L3).
        assert!(
            error
                .english
                .ends_with(&format!("c.hbt · OS raw text: {}", disk_full())),
            "{error:?}"
        );
        assert!(
            error
                .korean
                .ends_with(&format!("c.hbt · 운영체제 원문: {}", disk_full())),
            "{error:?}"
        );
        assert!(names(&parent).is_empty());
        let made = match create_example(&parent, &FILES, &mut fill) {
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
    /// has a `.gitignore` of the line `.hbstudio/runs/` and, since package LB-N (ADR 0057), the
    /// line `*.bench.local.toml`, beside its four files. Before FX-UI1b it had only the four
    /// files. Catches also a local bench layer git would take in.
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
            Ok(bytes) => assert_eq!(bytes, b".hbstudio/runs/\n*.bench.local.toml\n"),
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
        let mut stray_then_fail = |path: &Path, file: &mut File, bytes: &[u8]| {
            if path.ends_with("b.toml") {
                // A file this call did not write keeps the folder from being removed.
                fs::write(path.with_file_name("stray.txt"), b"x")?;
                Err(io::Error::from_raw_os_error(5))
            } else {
                made::fill(file, bytes)
            }
        };
        let Err(error) = create_example(&parent, &FILES, &mut stray_then_fail) else {
            panic!("the failed write was not reported");
        };
        let root = parent.join(EXAMPLE_FOLDER);
        let denied = io::Error::from_raw_os_error(5);
        assert!(
            error.korean.contains(&format!(
                "b.toml · 운영체제 원문: {denied} · 남은 폴더 {}: ",
                root.display()
            )),
            "{error:?}"
        );
        assert!(
            error.english.contains(&format!(
                "b.toml · OS raw text: {denied} · Remaining folder {}: ",
                root.display()
            )),
            "{error:?}"
        );
        // The file this call wrote is gone; the stray one stays with its folder.
        assert_eq!(names(&root), ["stray.txt"]);
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }

    /// BB-X-5: catches a rollback that removes another writer's file at the name of a file this
    /// call made. While the example is made, another writer tries to put its own `a.toml` in
    /// place of the one this call made (a replacing rename, a removal, a write over it): each
    /// is refused, since the file is held. The rollback after the failed third file removes
    /// exactly the files it made; the other writer's file stays with its bytes, and the folder
    /// it keeps is named as remaining. Before BB-FG the rename replaced `a.toml` and the
    /// rollback removed the other writer's bytes by that name.
    #[test]
    fn another_writers_file_is_not_removed_and_its_folder_is_named() {
        let parent = hbs_testkit::scratch_dir("example-other-writer");
        let root = parent.join(EXAMPLE_FOLDER);
        let theirs = root.join("theirs.toml");
        let mut refused = Vec::new();
        let mut another_writer = |path: &Path, file: &mut File, bytes: &[u8]| {
            if path.ends_with("c.hbt") {
                fs::write(&theirs, b"THEIRS")?;
                let mine = path.with_file_name("a.toml");
                refused.push(fs::rename(&theirs, &mine).is_err());
                refused.push(fs::remove_file(&mine).is_err());
                refused.push(fs::write(&mine, b"THEIRS").is_err());
                return Err(disk_full());
            }
            made::fill(file, bytes)
        };
        let Err(error) = create_example(&parent, &FILES, &mut another_writer) else {
            panic!("the failed write was not reported");
        };
        assert_eq!(refused, [true, true, true], "the made file was not held");
        assert_eq!(names(&root), ["theirs.toml"]);
        match fs::read(&theirs) {
            Ok(bytes) => assert_eq!(bytes, b"THEIRS"),
            Err(error) => panic!("the other writer's file is gone: {error}"),
        }
        let cause = format!(
            "c.hbt · 운영체제 원문: {} · 남은 폴더 {}: ",
            disk_full(),
            root.display()
        );
        assert!(error.korean.contains(&cause), "{error:?}");
        assert!(!error.korean.contains("남은 파일"), "{error:?}");
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }

    /// BB-X-9 in the example: catches a made file whose bytes could not be written and that
    /// could not be removed either, left unsaid. The second file's write fails after some of
    /// its bytes, and its rollback name is taken (a folder there), so it cannot be moved aside:
    /// it stays, and the failure names it with its path and the system's cause after the first
    /// cause, then the folder that stays with it, in both languages.
    #[test]
    fn a_made_file_that_cannot_be_removed_is_named_with_the_first_cause() {
        use std::io::Write;
        let parent = hbs_testkit::scratch_dir("example-left-file");
        let root = parent.join(EXAMPLE_FOLDER);
        let mut fail_and_block = |path: &Path, file: &mut File, bytes: &[u8]| {
            if path.ends_with("b.toml") {
                file.write_all(b"par")?;
                fs::create_dir(made::aside(path))?;
                return Err(disk_full());
            }
            made::fill(file, bytes)
        };
        let Err(error) = create_example(&parent, &FILES, &mut fail_and_block) else {
            panic!("the failed write was not reported");
        };
        let b = root.join("b.toml");
        for (text, marker, file, folder) in [
            (&error.korean, "운영체제 원문", "남은 파일", "남은 폴더"),
            (
                &error.english,
                "OS raw text",
                "Remaining file",
                "Remaining folder",
            ),
        ] {
            let start = format!(
                "{0} · {marker}: {1} · {file} {0}: ",
                b.display(),
                disk_full()
            );
            assert!(text.starts_with(&start), "{text}");
            let folder = format!(" · {folder} {}: ", root.display());
            assert!(text.contains(&folder), "{text}");
        }
        assert_eq!(names(&root), ["b.toml", "b.toml.hbs-rollback"]);
        if let Err(error) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {error}", parent.display());
        }
    }
}
