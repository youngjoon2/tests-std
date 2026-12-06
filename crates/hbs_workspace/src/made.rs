//! The files a creation makes, the example's and a new project's (BB-X-5, BB-X-9;
//! `hbs_workspace.md` "예제 만들기" and 27.3.2 "쓰기"). Every function here blocks on the file
//! system and runs on the gpui background executor.
//!
//! - Each file is made new (`create_new`) and stays open until the creation ends, shared for
//!   reading only. Meanwhile no other writer can write it, rename it, replace it or remove it
//!   (each of those opens it for writing or deleting and is refused), so the file at that name
//!   is the one this creation made.
//! - A file is this creation's as soon as it is made, filled or not: one whose bytes could not
//!   be written is removed with the others (BB-X-9).
//! - A rollback moves each file it made aside by that file's own handle
//!   (`hbs_files::rename_handle_no_replace`, never by its name) to `<name>.hbs-rollback` beside
//!   it, then marks that handle for deletion on close. The name another writer would use is never removed by
//!   name, so a file another writer put there is not touched (BB-X-5).
//! - A file that could not be moved aside or removed stays, and is named with where it stays
//!   and the system's cause after the creation's first cause (`Remaining file {path}: {cause}`
//!   / `남은 파일 {경로}: {원인}`), as a folder that could not be removed is
//!   (`Remaining folder {path}: {cause}` / `남은 폴더 {경로}: {원인}`).

use crate::disk::io_failure;
use crate::document_words::system_text_in;
use hbs_schema::language::LocalizedText;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// `GENERIC_WRITE | DELETE`: the file's bytes, and its own move aside by its handle.
const WRITE_AND_DELETE: u32 = 0x4001_0000;
/// `FILE_SHARE_READ`: while the creation holds the file, another program may read it and
/// nothing else.
const SHARE_READ: u32 = 0x0000_0001;
/// What a file a rollback removes is renamed to first: its own name with this end, beside it.
pub(crate) const ASIDE_END: &str = ".hbs-rollback";

/// How a creation fills one file it made at the path given: [`fill`], or a test's own way.
pub(crate) type Fill<'a> = dyn FnMut(&Path, &mut File, &[u8]) -> io::Result<()> + 'a;

/// The files one creation made, each held open (shared for reading only) until it ends.
pub(crate) struct Made {
    files: Vec<(PathBuf, File)>,
}

/// A file a failed creation made and could not remove: where it stays and why.
pub(crate) struct Left {
    pub(crate) path: PathBuf,
    pub(crate) cause: io::Error,
}

impl Made {
    pub(crate) fn new() -> Self {
        Self { files: Vec::new() }
    }

    /// Makes `path` as a new file (one already there is not replaced: the error is the
    /// system's `AlreadyExists`) and holds it; `fill` writes its bytes. The file is this
    /// creation's whether `fill` succeeds or not, so a rollback removes it too (BB-X-9).
    pub(crate) fn create(
        &mut self,
        path: &Path,
        fill: impl FnOnce(&mut File) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .access_mode(WRITE_AND_DELETE)
            .share_mode(SHARE_READ)
            .open(path)?;
        let filled = fill(&mut file);
        self.files.push((path.to_owned(), file));
        filled
    }

    /// Removes every file this creation made, the last made first, each by its own handle
    /// (module comment). The files that stay, in the order they were made.
    pub(crate) fn remove(self) -> Vec<Left> {
        let mut left: Vec<Left> = self
            .files
            .into_iter()
            .rev()
            .filter_map(|(path, file)| remove_held(&path, file).err())
            .collect();
        left.reverse();
        left
    }
}

/// `bytes` written to `file` and synced: what a creation fills each file with.
pub(crate) fn fill(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    file.write_all(bytes)?;
    file.sync_all()
}

/// `path` with [`ASIDE_END`] after its file name.
pub(crate) fn aside(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(ASIDE_END);
    path.with_file_name(name)
}

/// Moves `file`, made at `path`, aside and marks it for deletion through the same handle. When it
/// cannot be moved it stays at `path`; when it cannot be removed it stays aside.
fn remove_held(path: &Path, file: File) -> Result<(), Left> {
    let aside = aside(path);
    if let Err(cause) = hbs_files::rename_handle_no_replace(&file, &aside) {
        return Err(Left {
            path: path.to_owned(),
            cause,
        });
    }
    hbs_files::delete_on_close(&file).map_err(|cause| Left { path: aside, cause })
}

/// The creation's first cause, then each file it left and, when its folder could not be
/// removed, that folder with the system's cause, in both screen languages.
pub(crate) fn failure(
    cause: LocalizedText,
    left: &[Left],
    folder: Option<(&Path, &io::Error)>,
) -> LocalizedText {
    LocalizedText::render(|lang| {
        let mut text = cause.text(lang).to_owned();
        for file in left {
            text.push_str(&hbs_schema::human_format!(
                lang,
                " · Remaining file {}: {}",
                " · 남은 파일 {}: {}",
                file.path.display(),
                system_text_in(lang, &io_failure(&file.cause))
            ));
        }
        if let Some((path, cause)) = folder {
            text.push_str(&hbs_schema::human_format!(
                lang,
                " · Remaining folder {}: {}",
                " · 남은 폴더 {}: {}",
                path.display(),
                system_text_in(lang, &io_failure(cause))
            ));
        }
        text
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_deletes_the_held_object_and_keeps_a_new_owner_of_the_name() {
        let root = hbs_testkit::scratch_dir("rollback-held-object");
        let path = root.join("example.hbt");
        let mut made = Made::new();
        let mut duplicate = None;
        made.create(&path, |file| {
            duplicate = Some(file.try_clone()?);
            fill(file, b"original")
        })
        .unwrap();
        // The duplicate prevents a fresh DELETE open. It does not prevent deletion
        // through the original handle, which takes effect when the duplicate closes.
        assert!(made.remove().is_empty());
        std::fs::write(&path, b"replacement").unwrap();
        drop(duplicate);
        assert!(!aside(&path).exists());
        assert_eq!(std::fs::read(&path).unwrap(), b"replacement");
        std::fs::remove_dir_all(root).unwrap();
    }
}
