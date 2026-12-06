//! The fault simulator's part of the start (`hbs_sim.md` 28.5, 28.6 and 28.8): the files
//! beside its own executable, the read of its fault plan, and the application of that plan to
//! the session.
//!
//! Only the test-only executable `hbs-sim-faults.exe` takes this path; the product host
//! `hbs-sim.exe` never reads a fault plan (`hbs_sim.md` 28.5). A test places the fault simulator
//! in an install layout under the file name `hbs-sim.exe`, with the plan file beside it, the way
//! the replay peer is placed (`hbs_testkit.md` 6.1): for a copy `<layout>\hbs-sim.exe` the plan is
//! `<layout>\hbs-sim.exe.faults` and the journal of the safe plan (section 29) is
//! `<layout>\hbs-sim.exe.journal`.
//!
//! The plan is decoded and validated before serving; the journal is created after stdio setup.

mod decode;

use hbs_files::{InputError, read_input};
use hbs_schema::human_text;
use hbs_schema::language::{LocalizedText, RawSource};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::session::Session;

/// Appended to the fault simulator's own file name to name its fault plan (`hbs_sim.md` 28.5).
pub const FAULTS_SUFFIX: &str = ".faults";

/// Appended to the fault simulator's own file name to name the journal it writes the lines of
/// the safe plan of a serving that ends without `shutdown` to (`hbs_sim.md` 29.2): made new at
/// the end of its start, never over a file already there.
pub const JOURNAL_SUFFIX: &str = ".journal";

/// `<program>` + [`FAULTS_SUFFIX`]: the fault plan a fault simulator placed at `program` reads.
pub fn faults_path(program: &Path) -> PathBuf {
    with_suffix(program, FAULTS_SUFFIX)
}

/// `<program>` + [`JOURNAL_SUFFIX`]: the journal a fault simulator placed at `program` writes.
pub fn journal_path(program: &Path) -> PathBuf {
    with_suffix(program, JOURNAL_SUFFIX)
}

fn with_suffix(program: &Path, suffix: &str) -> PathBuf {
    let mut path = OsString::from(program.as_os_str());
    path.push(suffix);
    PathBuf::from(path)
}

/// Why the fault simulator did not start serving, beyond the reasons of the product's start
/// (`hbs_sim.md` 28.6, exit code 2).
#[derive(Debug)]
pub enum FaultStartError {
    /// The path of this executable is not known, so neither is the plan beside it. `detail` is
    /// the system's message, as written.
    Program { detail: String },
    /// The fault plan beside this executable cannot be read.
    Read(InputError),
    /// A decoded plan, its application, or creation of the new journal failed.
    Invalid {
        path: PathBuf,
        detail: LocalizedText,
    },
}

/// The bytes of the fault plan beside `program`, read as exact bytes (`hbs_sim.md` 28.6).
pub fn read_plan(program: &Path) -> Result<Vec<u8>, FaultStartError> {
    read_input(&faults_path(program), None)
        .map(|file| file.bytes)
        .map_err(FaultStartError::Read)
}

/// The session with the fault plan of `bytes` (`hbs_sim.md` 28.6 to 28.8): the plan decoded,
/// the world built with it (`World::with_faults`), the host's share of its faults and the
/// journal set up.
///
pub fn apply(bytes: &[u8], session: Session, program: &Path) -> Result<Session, FaultStartError> {
    decode::plan(bytes)
        .and_then(|plan| {
            session
                .with_faults(plan)
                .map_err(|error| crate::text::sim_error(&error))
        })
        .map_err(|detail| FaultStartError::Invalid {
            path: faults_path(program),
            detail,
        })
}

/// The stderr text of a failure of the fault simulator's start: the file and what is wrong
/// there (ER-2), in both languages ([`crate::text::on_console`] writes the English). The detail
/// text is not part of the contract. The system's message is outside text: the Korean marks it
/// (`운영체제 원문`); the English keeps the bytes it had.
pub fn describe(error: &FaultStartError) -> LocalizedText {
    match error {
        FaultStartError::Program { detail } => crate::text::raw_after(
            format!(
                "the path of this executable, beside which the fault plan is, is not known: {detail}"
            ),
            "결함 계획이 곁에 있는 이 실행 파일의 경로를 알 수 없음",
            RawSource::Os,
            &detail,
        ),
        FaultStartError::Read(InputError::Read { path, detail }) => {
            let path = path.display();
            crate::text::raw_after(
                format!("{path}: the fault plan cannot be read: {detail}"),
                &format!("{path}: 결함 계획을 읽을 수 없음"),
                RawSource::Os,
                &detail,
            )
        }
        // `read_input` sets no limit; the arm says a limit's words should a limited read give
        // one (package FU-LIM: `InputError::Limit`).
        FaultStartError::Read(InputError::Limit { path, exceeded }) => human_text!(
            |lang| "{}: the fault plan cannot be read: {}",
            "{}: 결함 계획을 읽을 수 없음: {}",
            path.display(),
            exceeded.message_in(lang)
        ),
        FaultStartError::Read(InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => {
            let (path, actual, expected) = (path.display(), actual.as_str(), expected.as_str());
            human_text!(
                "{path}: the fault plan has digest {actual}, not {expected}",
                "{path}: 결함 계획의 다이제스트 {actual}, 기대한 다이제스트 {expected}"
            )
        }
        FaultStartError::Read(InputError::PathForm { text }) => human_text!(
            "{text}: the fault plan's path is not a path this host reads",
            "{text}: 이 호스트가 읽는 경로가 아닌 결함 계획의 경로"
        ),
        FaultStartError::Invalid { path, detail } => LocalizedText {
            english: format!("{}: {}", path.display(), detail.english),
            korean: format!("{}: {}", path.display(), detail.korean),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{FaultStartError, decode, describe, faults_path, read_plan};
    use crate::safety::Journal;
    use crate::text::check::no_english_prose;

    /// Nothing is created at these paths: the reads and the journal's creation fail.
    fn not_there(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("EXAMPLE-not-there")
            .join(name)
    }

    /// The fault simulator's own start failures in both languages: a plan that is not there, a
    /// journal that cannot be created, a plan that is not taken, an executable whose path is not
    /// known. The Korean has no English prose outside the system's text after its raw marker;
    /// the English is the text the stderr line carried before. The slips: a Korean template left
    /// as the English sentence, the system's message without its raw marker, an English text
    /// changed on its way to the pair.
    #[test]
    fn each_fault_start_failure_says_what_is_wrong_in_both_languages() {
        let program = not_there("hbs-sim.exe");
        let Err(unread) = read_plan(&program) else {
            panic!("a plan that is not there is read");
        };
        let journal = not_there("hbs-sim.exe.journal");
        let Err(uncreated) = Journal::open(Some(journal.as_path())) else {
            panic!("a journal in a folder that is not there is created");
        };
        let Err(detail) = decode::plan(b"schema = 2\n") else {
            panic!("a plan of another schema is taken");
        };
        let invalid = FaultStartError::Invalid {
            path: PathBuf::from("EXAMPLE.faults"),
            detail,
        };
        let unknown = FaultStartError::Program {
            detail: "EXAMPLE system text".to_owned(),
        };
        let unread = describe(&unread);
        assert!(
            unread.english.starts_with(&format!(
                "{}: the fault plan cannot be read: ",
                faults_path(&program).display()
            )),
            "{unread:?}"
        );
        let uncreated = describe(&uncreated);
        assert!(
            uncreated.english.starts_with(&format!(
                "{}: the new journal cannot be created: ",
                journal.display()
            )),
            "{uncreated:?}"
        );
        let invalid = describe(&invalid);
        assert_eq!(
            invalid.english,
            "EXAMPLE.faults: the fault plan schema is not 1"
        );
        let unknown = describe(&unknown);
        assert_eq!(
            unknown.english,
            "the path of this executable, beside which the fault plan is, is not known: EXAMPLE \
             system text"
        );
        for text in [&unread, &uncreated, &unknown] {
            assert!(text.korean.contains(" · 운영체제 원문: "), "{text:?}");
        }
        for text in [unread, uncreated, invalid, unknown] {
            no_english_prose(&text.korean);
        }
    }
}
