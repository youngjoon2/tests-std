//! `hbs convert <test.csv> <new.hbt> [--draft]` (ADR 0038 and 0056, `hbs_cli.md` 23): a CSV
//! test file made into a new `.hbt` file, the strict conversion or the draft import.
//!
//! The registry is the one a test file at the new file's place reads (20.4 A2, A3): the packs'
//! maps say what the CSV commands are. Nothing runs, no engine starts and no device is touched.
//! The new file is made only when it is not there; a file there is never written over.

use std::io::Write;
use std::path::Path;

use hbs_files::{
    InputClass, SaveBaseline, SaveFailure, prepare_save, read_input_limited, save_file,
};
use hbs_plan::scenario_csv::{self, Format, Refusal, TimeHeader};
use hbs_text::{TextDocument, TextError};

use crate::command::ConvertRequest;
use crate::diagnostic::utf8_place;
use crate::error::CliError;
use crate::install::Install;
use crate::text::{self, say};

/// The exit code of `hbs convert` (`hbs_cli.md` 23.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConvertCode {
    /// The new file was made: every row converted.
    Converted = 0,
    /// The new file was made as a draft with `unconverted` lines: it does not run until they
    /// are converted again or written in `.hbt`.
    Unconverted = 1,
    /// Nothing was made: the CSV did not convert (or has no draft), could not be read, or the
    /// new file is there already or could not be written.
    Errored = 2,
}

/// `hbs convert` (`hbs_cli.md` 23): reads `request.source`, converts it with the packs' maps
/// of the registry at `request.destination`'s place, and makes `request.destination`. A strict
/// conversion that refuses, and a draft that the CSV has none of, write every refusal to `err`
/// in the words of `scenario_csv::Refusal::label`, one line each after the CSV file's path, and
/// make nothing. A draft writes its one summary line to `out`; a CSV whose time column is headed
/// `Timeout` writes, before it, the line that says it was read as `WindowTime` (ADR 0066).
pub fn convert(
    request: &ConvertRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ConvertCode, CliError> {
    let language = crate::presentation::language();
    if request.destination.exists() {
        say(err, &exists(&request.destination));
        return Ok(ConvertCode::Errored);
    }
    let bytes = match read_input_limited(&request.source, None, InputClass::Test.limits()) {
        Ok(file) => file.bytes,
        Err(error) => {
            say(err, &text::input(&error));
            return Ok(ConvertCode::Errored);
        }
    };
    let document = match TextDocument::parse(&bytes) {
        Ok(document) => document,
        Err(TextError::InvalidUtf8 {
            valid_up_to,
            error_len,
        }) => {
            say(
                err,
                &text::not_utf8(
                    &request.source,
                    &utf8_place(&bytes, valid_up_to),
                    &text::bytes_shown(&bytes, valid_up_to, error_len),
                ),
            );
            return Ok(ConvertCode::Errored);
        }
    };
    let registry = crate::loader::conversion_registry(&request.destination, install, err)?;
    let (made, summary) = if request.draft {
        match scenario_csv::draft(&document, &registry) {
            Ok(draft) => {
                let summary = summary(&request.destination, &draft, language);
                let code = if draft.unconverted_lines() == 0 {
                    ConvertCode::Converted
                } else {
                    ConvertCode::Unconverted
                };
                ((draft.text, code), Some(summary))
            }
            Err(refusals) => return Ok(refused(&request.source, &refusals, err)),
        }
    } else {
        match scenario_csv::convert(&document, Format::Csv, &registry) {
            Ok(text) => ((text, ConvertCode::Converted), None),
            Err(refusals) => return Ok(refused(&request.source, &refusals, err)),
        }
    };
    let (text, code) = made;
    if let Err(code) = store(&request.destination, text.as_bytes(), err) {
        return Ok(code);
    }
    // The earlier header of the time column was read as `WindowTime` (ADR 0066): said, so the
    // new file does not look as if the CSV had the header the conversion writes.
    let alias = (scenario_csv::time_header(&document) == Some(TimeHeader::Timeout))
        .then(|| timeout_read(&request.source));
    for line in alias.into_iter().chain(summary) {
        if let Err(error) = writeln!(out, "{line}") {
            say(err, &text::output(&error.to_string()));
            break;
        }
    }
    Ok(code)
}

/// The CSV names its time column `Timeout`: it was read as `WindowTime` (ADR 0066).
fn timeout_read(source: &Path) -> String {
    crate::console_format!(
        "{} · header Timeout read as WindowTime",
        "{} · 머리 Timeout을 WindowTime으로 읽음",
        source.display()
    )
}

/// Each refusal on its line after the CSV file's path, then the line that says nothing was made.
fn refused(source: &Path, refusals: &[Refusal], err: &mut dyn Write) -> ConvertCode {
    let language = crate::presentation::language();
    for refusal in refusals {
        say(
            err,
            &format!("{}:{}", source.display(), refusal.label(language)),
        );
    }
    say(err, &not_converted(source, refusals.len()));
    ConvertCode::Errored
}

/// Makes `destination` with `bytes`, only when it is not there (`SaveBaseline::Absent`).
fn store(destination: &Path, bytes: &[u8], err: &mut dyn Write) -> Result<(), ConvertCode> {
    let saved =
        prepare_save(destination).and_then(|target| save_file(target, bytes, SaveBaseline::Absent));
    match saved {
        Ok(()) => Ok(()),
        Err(SaveFailure::ChangedOnDisk { .. }) => {
            say(err, &exists(destination));
            Err(ConvertCode::Errored)
        }
        Err(SaveFailure::Step {
            step,
            failure,
            leftover,
        }) => {
            say(err, &text::save_failed(destination, step, &failure.detail));
            if let Some(leftover) = &leftover {
                say(
                    err,
                    &text::leftover(&leftover.path, &leftover.failure.detail),
                );
            }
            Err(ConvertCode::Errored)
        }
    }
}

/// The new file is there already: it is not written over.
fn exists(path: &Path) -> String {
    crate::console_format!(
        "hbs: {}: the file already exists. Not written",
        "hbs: {}: 파일이 이미 있다. 쓰지 않았다",
        path.display()
    )
}

/// The CSV file did not convert: `count` refusals were written above.
fn not_converted(path: &Path, count: usize) -> String {
    crate::console_format!(
        "hbs: {}: not converted ({count} listed above). Nothing written",
        "hbs: {}: 변환하지 않았다(위에 적은 {count}개). 아무것도 쓰지 않았다",
        path.display()
    )
}

/// The one line of a draft (`hbs_cli.md` 23.3): the fixed word of a draft with its count of
/// `unconverted` lines (`ux.md` 3), the new file, the rows that converted, and the count of each
/// reason, in the reasons' order.
fn summary(
    path: &Path,
    draft: &scenario_csv::Draft,
    language: hbs_schema::language::Language,
) -> String {
    let reasons: Vec<String> = draft
        .unconverted
        .iter()
        .map(|(reason, count)| {
            format!(
                "{} {count}",
                scenario_csv::unconverted_label(*reason, language)
            )
        })
        .collect();
    let head = scenario_csv::draft_label(draft.unconverted_lines(), language);
    let reasons = if reasons.is_empty() {
        String::new()
    } else {
        format!(" · {}", reasons.join(", "))
    };
    hbs_schema::human_format!(
        language,
        "{head} · {} · rows converted {}{reasons}",
        "{head} · {} · 바뀐 행 {}{reasons}",
        path.display(),
        draft.converted
    )
}
