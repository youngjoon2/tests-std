//! Package FX-CLI2 (FR judgment 96, 99 and its section 9): the rest of the command line.
//!
//! - `check`: `hbs check` and `hbs plan` show the roles the simulation model names that the
//!   profile does not have (FR-VER-4).
//! - `permits`: `hbs permit list` shows this PC's unattended permits (FR-GAP-1).
//! - `bench_session`, `machine`, `sources`: the words of the bench session and of the PC store
//!   host follow the console language, the record's values do not (FX-CLI request 4).
//!
//! The process tests run the real `hbs.exe` with no `--lang`, with `--lang en` and with
//! `--lang ko` (the brief's acceptance). The helpers are this module's own (`tests/support` is
//! another package's).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator};

mod bench_session;
mod check;
mod machine;
mod permits;
mod sources;

/// The three selections: none (English), English, Korean.
const LANGS: [Option<&str>; 3] = [None, Some("en"), Some("ko")];

/// The real `hbs.exe` cargo built.
fn exe() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_hbs"))
}

/// The arguments of the `--lang` selection, then `args`.
fn with_lang(lang: Option<&str>, args: &[OsString]) -> Vec<OsString> {
    let mut all = Vec::<OsString>::new();
    if let Some(code) = lang {
        all.extend([OsString::from("--lang"), OsString::from(code)]);
    }
    all.extend(args.iter().cloned());
    all
}

/// `hbs.exe` at `exe` with `args` after the `--lang` selection, in `cwd`. A real `hbs.exe`
/// reads this PC's user pack place: held to be empty first, as every process test does.
fn hbs(exe: &Path, lang: Option<&str>, args: &[OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    run_bounded(exe, &with_lang(lang, args), cwd, b"", PROGRAM)
}

fn os(text: &str) -> OsString {
    OsString::from(text)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The words of `english` without a selection and with `en`, of `korean` with `ko`.
fn pick<'a>(lang: Option<&str>, english: &'a str, korean: &'a str) -> &'a str {
    if lang == Some("ko") { korean } else { english }
}

/// A folder of its own for one language under `case`.
fn folder_for(case: &Path, lang: Option<&str>) -> PathBuf {
    let folder = case.join(lang.unwrap_or("default"));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// An install with the real simulator and the scenario project of stage 1 beside it.
fn layout(case: &Path) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("설치"), Simulator::Real);
    let project = support::project(&case.join("프로젝트"));
    (exe, project)
}
