//! `hbs fmt <file.hbt>... [--check]` (`hbs_cli.md` 19): puts test files into the standard form
//! of `hbs_script::format`, or with `--check` names the files that would change.
//!
//! Every file is read, formatted and saved on its own, in the order given; a file that fails
//! does not stop the others. The exit code is the largest of the files' codes. The rules of the
//! standard form are `hbs_script`'s; this module only applies its patches and saves the result
//! (ER-7). No warning and no stage label is written: formatting is no check (19.7).

use std::io::Write;
use std::path::Path;

use hbs_files::read_input;
use hbs_schema::{Layer, Severity};
use hbs_script::FormatRefusal;
use hbs_text::{Patch, TextBuffer, TextDocument, TextError};

use crate::command::FmtRequest;
use crate::diagnostic::{line, utf8_place};
use crate::save::{save, temporary_beside};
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
/// and `out` gets nothing. A file whose bytes are already the standard form is never written.
/// Every failure has its message on `err` (`hbs_cli.md` 19.8) and gives that file the code
/// [`FmtCode::Errored`]; the next file is still done.
pub fn fmt(request: &FmtRequest, out: &mut dyn Write, err: &mut dyn Write) -> FmtCode {
    let mut files = Files {
        check: request.check,
        saves: 0,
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
    /// How many saves this call began: the number in the name of the next temporary file.
    saves: u64,
    /// The output failed once: its message was written, and no later line is tried.
    out_broken: bool,
}

impl Files {
    /// One file: read, read as text, parse, format, and check or save.
    fn one(&mut self, path: &Path, out: &mut dyn Write, err: &mut dyn Write) -> FmtCode {
        let bytes = match read_input(path, None) {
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
                    say(err, &line(path, &document, diagnostic));
                }
                say(err, &text::fmt_refused(path, errors));
                return FmtCode::Errored;
            }
        };
        if patches.is_empty() {
            return FmtCode::Clean;
        }
        let formatted = applied(document, &patches);
        if formatted == bytes {
            return FmtCode::Clean;
        }
        if self.check {
            self.name(path, out, err);
            return FmtCode::WouldChange;
        }
        self.saves += 1;
        match save(&formatted, path, &temporary_beside(path, self.saves)) {
            Ok(()) => FmtCode::Clean,
            Err(failure) => {
                say(err, &text::save_failed(path, failure.step, &failure.detail));
                if let Some(leftover) = &failure.leftover {
                    say(err, &text::leftover(&leftover.path, &leftover.detail));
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
