//! `hbs fmt <file.hbt>... [--check]` (`hbs_cli.md` 19): puts test files into the standard form
//! of `hbs_script::format`, or with `--check` names the files that would change.
//!
//! Every file is read, formatted and saved on its own, in the order given; a file that fails
//! does not stop the others. The exit code is the largest of the files' codes. The rules of the
//! standard form are `hbs_script`'s; this module only applies its patches and saves the result
//! (ER-7), never over a file that changed on disk after it was read. No warning and no stage
//! label is written: formatting is no check (19.7).

use std::io::Write;
use std::path::Path;

use hbs_files::{InputClass, MissingFile, SaveBaseline, SaveFailure, prepare_save, save_file};
use hbs_schema::{Layer, Severity};
use hbs_script::FormatRefusal;
use hbs_text::{Patch, TextBuffer, TextDocument, TextError};

use crate::command::FmtRequest;
use crate::diagnostic::{line, utf8_place};
use crate::reading::read_input_limited;
use crate::text::{self, say};

/// The exit code of `hbs fmt` (`hbs_cli.md` 19.3). The variants are in the order of their
/// weight: the code of several files is the largest of theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FmtCode {
    /// Nothing to change, or every file that changes was written.
    Clean = 0,
    /// `--check` found a file that would change.
    WouldChange = 1,
    /// A file could not be read, is not UTF-8, was refused by `format`, or could not be saved.
    Errored = 2,
}

/// Runs `hbs fmt` on `request.files`, in their order: a file given twice is formatted twice.
///
/// With `request.check` nothing is written; the path of every file that would change is one
/// line on `out`. Without it a file that changes is saved through a temporary file beside it
/// and `out` gets nothing; a file whose bytes on disk are no longer the ones it was read with
/// is not written. A file whose bytes are already the standard form is never written. Every
/// failure has its message on `err` (`hbs_cli.md` 19.8) and gives that file the code
/// [`FmtCode::Errored`]; the next file is still done.
pub fn fmt(request: &FmtRequest, out: &mut dyn Write, err: &mut dyn Write) -> FmtCode {
    let mut files = Files {
        check: request.check,
        out_broken: false,
    };
    let mut code = FmtCode::Clean;
    for path in &request.files {
        code = code.max(files.one(path, out, err));
    }
    code
}

/// The state of one call across its files.
struct Files {
    check: bool,
    /// The output failed once: its message was written, and no later line is tried.
    out_broken: bool,
}

impl Files {
    /// One file: read, read as text, parse, format, and check or save.
    fn one(&mut self, path: &Path, out: &mut dyn Write, err: &mut dyn Write) -> FmtCode {
        let bytes = match read_input_limited(path, None, InputClass::Test.limits()) {
            Ok(file) => file.bytes,
            Err(error) => {
                say(err, &text::input(&error));
                return FmtCode::Errored;
            }
        };
        let document = match TextDocument::parse(&bytes) {
            Ok(document) => document,
            Err(TextError::InvalidUtf8 {
                valid_up_to,
                error_len,
            }) => {
                let message = text::not_utf8(
                    path,
                    &utf8_place(&bytes, valid_up_to),
                    &text::bytes_shown(&bytes, valid_up_to, error_len),
                );
                say(err, &message);
                return FmtCode::Errored;
            }
        };
        let script = hbs_script::parse(&document);
        let patches = match hbs_script::format(&document, &script) {
            Ok(patches) => patches,
            Err(FormatRefusal::HasErrors) => {
                // The diagnostics of the layers that refuse, whatever their severity, in the
                // order of the list (`hbs_cli.md` 19.2 item 5).
                let mut errors = 0;
                for diagnostic in script.diagnostics.iter().filter(|diagnostic| {
                    matches!(diagnostic.layer, Layer::Syntax | Layer::Structure)
                }) {
                    if diagnostic.severity == Severity::Error {
                        errors += 1;
                    }
                    // The script's diagnostics name no other file (no `DiagnosticData::File`).
                    say(err, &line(path, &document, diagnostic, &[]));
                }
                say(err, &text::fmt_refused(path, errors));
                return FmtCode::Errored;
            }
        };
        // `format` gives a patch only where the bytes change (`hbs_script.md` 25): a file with
        // patches is one that changes (19.7 item 15).
        if patches.is_empty() {
            return FmtCode::Clean;
        }
        let formatted = applied(document, &patches);
        if self.check {
            self.name(path, out, err);
            return FmtCode::WouldChange;
        }
        self.store(path, &bytes, &formatted, err)
    }

    /// Saves `formatted` over `path`, whose bytes were `read` (19.2 item 2): the code of the
    /// file, and the message of a failure on `err`.
    fn store(
        &mut self,
        path: &Path,
        read: &[u8],
        formatted: &[u8],
        err: &mut dyn Write,
    ) -> FmtCode {
        let saved = prepare_save(path).and_then(|target| {
            save_file(
                target,
                formatted,
                SaveBaseline::Unchanged {
                    bytes: read,
                    missing: MissingFile::Refuse,
                },
            )
        });
        match saved {
            Ok(()) => FmtCode::Clean,
            Err(SaveFailure::ChangedOnDisk { .. }) => {
                say(err, &text::changed_on_disk(path));
                FmtCode::Errored
            }
            Err(SaveFailure::Step {
                step,
                failure,
                leftover,
            }) => {
                say(err, &text::save_failed(path, step, &failure.detail));
                if let Some(leftover) = &leftover {
                    say(
                        err,
                        &text::leftover(&leftover.path, &leftover.failure.detail),
                    );
                }
                FmtCode::Errored
            }
        }
    }

    /// The line of a file that would change. When the output fails, its message goes to `err`
    /// once (`hbs_cli.md` 8.5, `Output`); the code stays the one the file has.
    fn name(&mut self, path: &Path, out: &mut dyn Write, err: &mut dyn Write) {
        if self.out_broken {
            return;
        }
        if let Err(error) = writeln!(out, "{}", path.display()) {
            self.out_broken = true;
            say(err, &text::output(&error.to_string()));
        }
    }
}

/// The bytes of `document` with the patches of `format` applied. `format` gives patches that
/// lie on character boundaries of its document, in document order, none overlapping
/// (`hbs_script.md` 25); a patch the buffer refuses is a broken invariant of that crate (ER-5).
fn applied(document: TextDocument, patches: &[Patch]) -> Vec<u8> {
    let mut buffer = TextBuffer::new(document);
    match buffer.apply(patches) {
        Ok(_) => buffer.snapshot().as_bytes().to_vec(),
        Err(error) => unreachable!("the patches of `format` do not apply: {error:?}"),
    }
}

#[cfg(test)]
mod tests {
    //! What a run of `hbs.exe` cannot show: a file that changes on disk between its read and
    //! its save (19.2 item 2, 19.4 item 8). The slips these catch: such a file written over,
    //! made again when it is gone, said with another message, or given another code than 2.

    use std::fs;
    use std::path::Path;

    use hbs_testkit::scratch_dir;

    use super::{Files, FmtCode};

    fn files() -> Files {
        Files {
            check: false,
            out_broken: false,
        }
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_file_that_changed_on_disk_after_it_was_read_is_not_written_and_is_a_failure() {
        let folder = scratch_dir("cli-fmt-changed").join("정리 폴더");
        fs::create_dir(&folder).unwrap();
        let path = folder.join("a b.hbt");
        let read = b"uses   supply main\n";
        let formatted = b"uses supply main\n";
        let written_since = b"uses   supply main\n# written after the read\n";
        fs::write(&path, written_since).unwrap();
        let mut err = Vec::new();
        assert_eq!(
            files().store(&path, read, formatted, &mut err),
            FmtCode::Errored
        );
        let said = format!(
            "hbs: {}: 읽은 뒤 디스크에서 바뀌었다. 쓰지 않았다\n",
            path.display()
        );
        assert_eq!(String::from_utf8(err).unwrap(), said);
        assert_eq!(fs::read(&path).unwrap(), written_since);
        assert_eq!(names_in(&folder), ["a b.hbt"]);
        // Gone since the read: not made again.
        fs::remove_file(&path).unwrap();
        let mut err = Vec::new();
        assert_eq!(
            files().store(&path, read, formatted, &mut err),
            FmtCode::Errored
        );
        assert_eq!(String::from_utf8(err).unwrap(), said);
        assert!(names_in(&folder).is_empty());
        // The bytes that were read are still there: saved.
        fs::write(&path, read).unwrap();
        let mut err = Vec::new();
        assert_eq!(
            files().store(&path, read, formatted, &mut err),
            FmtCode::Clean
        );
        assert!(err.is_empty());
        assert_eq!(fs::read(&path).unwrap(), formatted);
        fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }

    #[test]
    fn fmt_and_the_shared_save_agree_on_unchanged_changed_missing_locked_and_readonly() {
        use hbs_files::{MissingFile, SaveBaseline, SaveFailure, prepare_save, save_file};
        use std::fs::OpenOptions;
        use std::os::windows::fs::OpenOptionsExt;

        let folder = scratch_dir("cli-fmt-common-save").join("공통 저장");
        fs::create_dir(&folder).unwrap();
        let path = folder.join("a.hbt");
        for state in ["unchanged", "changed", "missing", "locked", "readonly"] {
            fs::write(&path, if state == "changed" { b"bad" } else { b"old" }).unwrap();
            let permissions = fs::metadata(&path).unwrap().permissions();
            if state == "missing" {
                fs::remove_file(&path).unwrap();
            }
            if state == "readonly" {
                let mut readonly = permissions.clone();
                readonly.set_readonly(true);
                fs::set_permissions(&path, readonly).unwrap();
            }
            let held = if state == "locked" {
                Some(
                    OpenOptions::new()
                        .read(true)
                        .share_mode(0)
                        .open(&path)
                        .unwrap(),
                )
            } else {
                None
            };
            let shared = save_file(
                prepare_save(&path).unwrap(),
                b"new",
                SaveBaseline::Unchanged {
                    bytes: b"old",
                    missing: MissingFile::Refuse,
                },
            );
            if shared.is_ok() {
                fs::write(&path, b"old").unwrap();
            }
            let mut err = Vec::new();
            let code = files().store(&path, b"old", b"new", &mut err);
            drop(held);
            if state == "readonly" {
                fs::set_permissions(&path, permissions).unwrap();
            }
            let said = String::from_utf8(err).unwrap();
            match shared {
                Ok(()) => {
                    assert_eq!(code, FmtCode::Clean);
                    assert!(said.is_empty());
                }
                Err(SaveFailure::ChangedOnDisk { .. }) => {
                    assert_eq!(code, FmtCode::Errored);
                    assert_eq!(said, format!("{}\n", crate::text::changed_on_disk(&path)));
                }
                Err(SaveFailure::Step { step, leftover, .. }) => {
                    assert_eq!(code, FmtCode::Errored);
                    assert!(leftover.is_none());
                    assert!(
                        said.starts_with(&crate::text::save_failed(&path, step, "")),
                        "{said}"
                    );
                }
            }
            if state == "missing" {
                assert!(!path.exists());
            } else {
                assert_eq!(
                    fs::read(&path).unwrap(),
                    match state {
                        "unchanged" => b"new",
                        "changed" => b"bad",
                        _ => b"old",
                    }
                );
            }
            assert!(names_in(&folder).iter().all(|name| name == "a.hbt"));
        }
        fs::remove_dir_all(folder.parent().unwrap()).unwrap();
    }
}
