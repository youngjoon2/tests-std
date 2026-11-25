//! The folder of a new project and its writing. Every function here blocks on the file system
//! and runs on the gpui background executor.
//!
//! The project's folder is `<folder>\<name>`: a person chooses the folder and names the project,
//! as the example is made under the folder chosen. It must be absent or an empty folder; a
//! folder that holds anything is refused, never written into, and nothing is replaced.

use crate::disk::io_failure;
use crate::document_words::io_text_in;
use crate::new_project::NewProjectFiles;
use hbs_schema::Name;
use hbs_schema::language::LocalizedText;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The files of a project that [`create_new_project`] wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedProject {
    /// The project's folder.
    pub root: PathBuf,
    /// Its DUT profile.
    pub profile: PathBuf,
    /// Its start test.
    pub test: PathBuf,
}

/// `<folder>\<name>`, when a new project can be made there: `folder` is an absolute path of a
/// folder, `name` is a name (design 6.2), and `<folder>\<name>` is absent or an empty folder.
/// Otherwise why not, in both screen languages. Nothing is written.
pub fn new_project_place(folder: &Path, name: &str) -> Result<PathBuf, LocalizedText> {
    place(folder, name).map(|(root, _)| root)
}

/// Writes `files` into `<folder>\<name>`, which is checked as [`new_project_place`] checks it
/// and made when it is absent. Each file is a new file (`create_new`): a file that appeared
/// meanwhile is not replaced, and the write fails. The project is made whole or not at all
/// (FR-ALL-19, as the example): when a file cannot be written, the files this call wrote, and
/// the folder when this call made it, are removed again, and the first cause is returned. A
/// removal that fails too is named after it (`남은 폴더 {path}: {cause}`), and that folder stays.
pub fn create_new_project(
    folder: &Path,
    name: &str,
    files: &NewProjectFiles,
) -> Result<CreatedProject, LocalizedText> {
    let (root, absent) = place(folder, name)?;
    if absent {
        fs::create_dir(&root).map_err(|failure| system(&root, &failure))?;
    }
    let mut written = Vec::new();
    for (file, text) in files.files() {
        let path = root.join(file);
        if let Err(failure) = write_new(&path, text.as_bytes()) {
            let cause = system(&path, &failure);
            return Err(match remove_made(&root, absent, &written) {
                Ok(()) => cause,
                Err(left) => {
                    let left = system(&root, &left);
                    LocalizedText::render(|lang| {
                        hbs_schema::human_format!(
                            lang,
                            "{} · Remaining folder {}",
                            "{} · 남은 폴더 {}",
                            cause.text(lang),
                            left.text(lang)
                        )
                    })
                }
            });
        }
        written.push(path);
    }
    Ok(CreatedProject {
        profile: root.join(files.profile()),
        test: root.join(files.test()),
        root,
    })
}

/// The project's folder and whether it is absent (`false`: an empty folder that is there).
fn place(folder: &Path, name: &str) -> Result<(PathBuf, bool), LocalizedText> {
    if !folder.is_absolute() {
        return Err(LocalizedText {
            english: "An absolute folder path is required".into(),
            korean: "절대 폴더 경로 필요".into(),
        });
    }
    if Name::new(name).is_none() {
        return Err(hbs_schema::human_text!(
            "Invalid project name {}: letters, digits and _, not starting with a digit",
            "프로젝트 이름 형식이 아님 {}: 글자, 숫자, _이고 숫자로 시작하지 않음",
            name
        ));
    }
    match fs::metadata(folder) {
        Ok(found) if found.is_dir() => {}
        Ok(_) => return Err(not_a_folder(folder)),
        Err(failure) if failure.kind() == ErrorKind::NotFound => {
            return Err(hbs_schema::human_text!(
                "Folder not found · {}",
                "폴더 없음 · {}",
                folder.display()
            ));
        }
        Err(failure) => return Err(system(folder, &failure)),
    }
    let root = folder.join(name);
    // Not followed: a link at the project's place is no folder of its own.
    match fs::symlink_metadata(&root) {
        Err(failure) if failure.kind() == ErrorKind::NotFound => Ok((root, true)),
        Err(failure) => Err(system(&root, &failure)),
        Ok(found) if !found.is_dir() => Err(not_a_folder(&root)),
        Ok(_) => match fs::read_dir(&root) {
            Ok(mut entries) => match entries.next() {
                None => Ok((root, false)),
                Some(_) => Err(hbs_schema::human_text!(
                    "The folder is not empty · {}",
                    "폴더가 비어 있지 않음 · {}",
                    root.display()
                )),
            },
            Err(failure) => Err(system(&root, &failure)),
        },
    }
}

fn not_a_folder(path: &Path) -> LocalizedText {
    hbs_schema::human_text!("Not a folder · {}", "폴더가 아님 · {}", path.display())
}

/// The system's words for a failure at `path`: the same in both languages but for an empty
/// message (`hbs_workspace::document_words::io_text_in`).
fn system(path: &Path, failure: &io::Error) -> LocalizedText {
    let failure = io_failure(failure);
    LocalizedText::render(|lang| format!("{} · {}", path.display(), io_text_in(lang, &failure)))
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

/// Removes the files `written`, then the folder `root` when this call made it. The folder is
/// removed only when it is empty, so nothing another program put there goes with it.
fn remove_made(root: &Path, made: bool, written: &[PathBuf]) -> io::Result<()> {
    for path in written {
        fs::remove_file(path)?;
    }
    if made {
        fs::remove_dir(root)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a failed write that leaves the files written before it, or the folder this call
    /// made (FR-ALL-19 as the example): the third file cannot be made, nothing stays, and the
    /// same place works again.
    #[test]
    fn a_failed_write_leaves_nothing_and_the_same_place_works_again() {
        let parent = hbs_testkit::scratch_dir("newprj-failed-write");
        let files = NewProjectFiles::from_parts(
            vec![
                ("a.toml".into(), "a".into()),
                ("b.toml".into(), "b".into()),
                // A name the file system refuses: a file in a folder that is not there.
                ("missing/c.hbt".into(), "c".into()),
            ],
            "a.toml".into(),
        );
        let Err(failure) = create_new_project(&parent, "board", &files) else {
            panic!("the failed write was not reported");
        };
        assert!(failure.english.contains("c.hbt · "), "{failure:?}");
        assert_eq!(failure.english, failure.korean);
        assert!(!parent.join("board").exists());
        let files = NewProjectFiles::from_parts(
            vec![("a.toml".into(), "a".into()), ("b.toml".into(), "b".into())],
            "a.toml".into(),
        );
        let made = match create_new_project(&parent, "board", &files) {
            Ok(made) => made,
            Err(failure) => panic!("the second try failed: {failure:?}"),
        };
        assert_eq!(made.root, parent.join("board"));
        assert_eq!(made.profile, parent.join("board").join("a.toml"));
        match fs::read(parent.join("board").join("b.toml")) {
            Ok(bytes) => assert_eq!(bytes, b"b"),
            Err(failure) => panic!("reading b.toml failed: {failure}"),
        }
        if let Err(failure) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {failure}", parent.display());
        }
    }

    /// Catches a failed write into an empty folder that was there before that removes the
    /// folder: only what this call made goes.
    #[test]
    fn a_failed_write_into_an_empty_folder_keeps_the_folder() {
        let parent = hbs_testkit::scratch_dir("newprj-kept-folder");
        let root = parent.join("board");
        if let Err(failure) = fs::create_dir(&root) {
            panic!("making {} failed: {failure}", root.display());
        }
        let files = NewProjectFiles::from_parts(
            vec![
                ("a.toml".into(), "a".into()),
                ("missing/b.hbt".into(), "b".into()),
            ],
            "a.toml".into(),
        );
        assert!(create_new_project(&parent, "board", &files).is_err());
        assert!(root.is_dir());
        match fs::read_dir(&root) {
            Ok(mut entries) => assert!(entries.next().is_none()),
            Err(failure) => panic!("listing {} failed: {failure}", root.display()),
        }
        if let Err(failure) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {failure}", parent.display());
        }
    }
}
