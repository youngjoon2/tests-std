//! The folder of a new project and its writing. Every function here blocks on the file system
//! and runs on the gpui background executor.
//!
//! The project's folder is `<folder>\<name>`: a person chooses the folder and names the project,
//! as the example is made under the folder chosen. It must be absent or an empty folder; a
//! folder that holds anything is refused, never written into, and nothing is replaced.

use crate::disk::io_failure;
use crate::document_words::system_text_in;
use crate::made::{self, Made};
use crate::new_project::NewProjectFiles;
use hbs_schema::Name;
use hbs_schema::language::LocalizedText;
use std::fs;
use std::io::{self, ErrorKind};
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
/// (FR-ALL-19, as the example): when a file cannot be written, the files this call made, and
/// the folder when this call made it, are removed again, and the first cause is returned. Each
/// file is held while the project is made and a rollback removes exactly the files this call
/// made, a file whose bytes could not be written among them (BB-X-5, BB-X-9, `made`). What
/// could not be removed is named after the first cause, as the example names it
/// (`남은 파일 {경로}: {원인}`, `남은 폴더 {경로}: {원인}`), and stays: also in an empty folder
/// that was there before, so the next try's `폴더가 비어 있지 않음` has its reason on screen.
pub fn create_new_project(
    folder: &Path,
    name: &str,
    files: &NewProjectFiles,
) -> Result<CreatedProject, LocalizedText> {
    create_project(folder, name, files, &mut |_, file, bytes| {
        made::fill(file, bytes)
    })
}

/// [`create_new_project`] with the way one made file is filled given, so a test can make a
/// write fail (and act as another writer meanwhile).
fn create_project(
    folder: &Path,
    name: &str,
    files: &NewProjectFiles,
    fill: &mut made::Fill<'_>,
) -> Result<CreatedProject, LocalizedText> {
    let (root, absent) = place(folder, name)?;
    if absent {
        fs::create_dir(&root).map_err(|failure| system(&root, &failure))?;
    }
    let mut made = Made::new();
    for (file, text) in files.files() {
        let path = root.join(file);
        if let Err(failure) = made.create(&path, |handle| fill(&path, handle, text.as_bytes())) {
            let cause = system(&path, &failure);
            let left = made.remove();
            // Only a folder this call made is removed, and only when it is empty, so nothing
            // another program put there goes with it.
            let kept = if absent {
                fs::remove_dir(&root).err()
            } else {
                None
            };
            return Err(made::failure(
                cause,
                &left,
                kept.as_ref().map(|e| (root.as_path(), e)),
            ));
        }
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

/// The system's words for a failure at `path` (`hbs_workspace::document_words::io_text_in`):
/// the system's text, the same in both languages, or `시스템 오류 {code}` for an empty one; a
/// failure the system did not give says `시스템의 글 없음` in each language (judgment J85).
fn system(path: &Path, failure: &io::Error) -> LocalizedText {
    let failure = io_failure(failure);
    LocalizedText::render(|lang| format!("{} · {}", path.display(), system_text_in(lang, &failure)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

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
        assert!(
            failure.english.contains("c.hbt · OS raw text: "),
            "{failure:?}"
        );
        assert!(
            failure.korean.contains("c.hbt · 운영체제 원문: "),
            "{failure:?}"
        );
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

    fn three() -> NewProjectFiles {
        NewProjectFiles::from_parts(
            vec![
                ("a.toml".into(), "a".into()),
                ("b.toml".into(), "b".into()),
                ("c.hbt".into(), "c".into()),
            ],
            "a.toml".into(),
        )
    }

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = match fs::read_dir(folder) {
            Ok(entries) => entries
                .map(|entry| match entry {
                    Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                    Err(failure) => panic!("listing failed: {failure}"),
                })
                .collect(),
            Err(failure) => panic!("listing {} failed: {failure}", folder.display()),
        };
        names.sort();
        names
    }

    /// BB-X-5: catches a rollback that removes another writer's file at the name of a file this
    /// call made, into an absent folder and into an empty folder that was there. While the
    /// project is made, another writer tries to put its own `a.toml` in place of the one this
    /// call made (a replacing rename, a removal, a write over it): each is refused, since the
    /// file is held. The rollback after the failed third file removes exactly the files it
    /// made; the other writer's file stays with its bytes, in the folder that therefore stays
    /// (named as remaining when this call made it). Before BB-FG the rename replaced `a.toml`
    /// and the rollback removed the other writer's bytes by that name.
    #[test]
    fn another_writers_file_is_not_removed() {
        for there in [false, true] {
            let parent = hbs_testkit::scratch_dir("newprj-other-writer");
            let root = parent.join("board");
            if there && let Err(failure) = fs::create_dir(&root) {
                panic!("making {} failed: {failure}", root.display());
            }
            let theirs = root.join("theirs.toml");
            let mut refused = Vec::new();
            let mut another_writer = |path: &Path, file: &mut File, bytes: &[u8]| {
                if path.ends_with("c.hbt") {
                    fs::write(&theirs, b"THEIRS")?;
                    let mine = path.with_file_name("a.toml");
                    refused.push(fs::rename(&theirs, &mine).is_err());
                    refused.push(fs::remove_file(&mine).is_err());
                    refused.push(fs::write(&mine, b"THEIRS").is_err());
                    // The system's refusal of a full disk (`ERROR_DISK_FULL`).
                    return Err(io::Error::from_raw_os_error(112));
                }
                made::fill(file, bytes)
            };
            let Err(failure) = create_project(&parent, "board", &three(), &mut another_writer)
            else {
                panic!("the failed write was not reported");
            };
            assert_eq!(refused, [true, true, true], "the made file was not held");
            assert_eq!(names(&root), ["theirs.toml"]);
            match fs::read(&theirs) {
                Ok(bytes) => assert_eq!(bytes, b"THEIRS"),
                Err(failure) => panic!("the other writer's file is gone: {failure}"),
            }
            assert!(!failure.korean.contains("남은 파일"), "{failure:?}");
            let folder = format!(" · 남은 폴더 {}: ", root.display());
            assert_eq!(failure.korean.contains(&folder), !there, "{failure:?}");
            if let Err(failure) = fs::remove_dir_all(&parent) {
                panic!("removing {} failed: {failure}", parent.display());
            }
        }
    }

    /// BB-X-9: catches, in an empty folder that was there before, a made file whose bytes
    /// could not be written and that could not be removed either, left unsaid (the folder is not
    /// removed, so before BB-FG nothing named it and only the first cause came back). The second
    /// file's write fails after some of its bytes and its rollback name is taken (a folder
    /// there), so it cannot be moved aside: the failure names it with its path and the system's
    /// cause after the first cause, in both languages, and the next try at the same place is
    /// refused as not empty, with that folder, so the reason is on screen.
    #[test]
    fn a_made_file_left_in_a_folder_that_was_there_is_named() {
        use std::io::Write;
        let parent = hbs_testkit::scratch_dir("newprj-left-file");
        let root = parent.join("board");
        if let Err(failure) = fs::create_dir(&root) {
            panic!("making {} failed: {failure}", root.display());
        }
        let mut fail_and_block = |path: &Path, file: &mut File, bytes: &[u8]| {
            if path.ends_with("b.toml") {
                file.write_all(b"par")?;
                fs::create_dir(made::aside(path))?;
                // The system's refusal of a full disk (`ERROR_DISK_FULL`): its text is the cause.
                return Err(io::Error::from_raw_os_error(112));
            }
            made::fill(file, bytes)
        };
        let Err(failure) = create_project(&parent, "board", &three(), &mut fail_and_block) else {
            panic!("the failed write was not reported");
        };
        let b = root.join("b.toml");
        let full = io::Error::from_raw_os_error(112);
        for (text, marker, file) in [
            (&failure.korean, "운영체제 원문", "남은 파일"),
            (&failure.english, "OS raw text", "Remaining file"),
        ] {
            let said = format!("{0} · {marker}: {full} · {file} {0}: ", b.display());
            assert!(text.starts_with(&said), "{text}");
            assert!(!text.contains("남은 폴더") && !text.contains("Remaining folder"));
        }
        assert_eq!(names(&root), ["b.toml", "b.toml.hbs-rollback"]);
        match new_project_place(&parent, "board") {
            Err(refused) => assert_eq!(
                refused.korean,
                format!("폴더가 비어 있지 않음 · {}", root.display())
            ),
            Ok(place) => panic!(
                "the place with the left file was taken: {}",
                place.display()
            ),
        }
        if let Err(failure) = fs::remove_dir_all(&parent) {
            panic!("removing {} failed: {failure}", parent.display());
        }
    }
}
