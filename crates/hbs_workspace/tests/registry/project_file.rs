//! A project file that cannot be used (27.30 item 3): one that is no TOML, one that does not
//! decode, one that cannot be read. Each is a `Problem` of its path, and the registry is built
//! without the project: no project place (the example project's `acme.relay8` is not in it),
//! no pin, so it is `std_registry()`. A root that cannot be looked up is the same.

use std::fs::{self, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::fixtures::std_registry;
use hbs_schema::Severity;
use hbs_workspace::{FindProjectError, ProjectFileProblem, ProjectFileState, TomlError};

use super::{open_folder, ready};
use crate::support::{Scratch, Services, example_project};

/// Opens the example project whose `hbstudio.toml` holds `text` (or is held open while it is
/// read when `text` is `None`), and answers the problem the registry carries, after checking
/// that the registry was built without the project.
fn problem_of(prefix: &str, text: Option<&[u8]>, cx: &mut TestAppContext) -> ProjectFileProblem {
    let scratch = Scratch::new(prefix);
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let file = example.join("hbstudio.toml");
    let held = match text {
        Some(text) => {
            write(&file, text);
            None
        }
        None => Some(hold_exclusively(&file)),
    };
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let ready = ready(&services, cx);
    drop(held);
    hbs_files::fixtures::assert_archived_registry(&ready.snapshot().registry, std_registry());
    let ProjectFileState::Problem { path, problem } = ready.project_file() else {
        panic!("the project file has a problem: {:?}", ready.project_file());
    };
    assert_eq!(**path, *file);
    let problem = problem.clone();
    scratch.finish();
    problem
}

fn write(file: &Path, text: &[u8]) {
    if let Err(error) = fs::write(file, text) {
        panic!("writing {} failed: {error}", file.display());
    }
}

/// `file`, opened by the test and shared with nobody: another handle can look at its
/// attributes but not read it. Dropping the value closes it.
fn hold_exclusively(file: &Path) -> fs::File {
    match OpenOptions::new().read(true).share_mode(0).open(file) {
        Ok(held) => held,
        Err(error) => panic!("opening {} failed: {error}", file.display()),
    }
}

#[gpui::test]
fn a_project_file_that_is_no_toml_is_not_bound_against(cx: &mut TestAppContext) {
    let problem = problem_of("registry-not-toml", Some(b"schema = \n"), cx);
    let ProjectFileProblem::NotToml(TomlError::Syntax { excerpt, .. }) = problem else {
        panic!("a syntax error: {problem:?}");
    };
    assert_eq!(excerpt.map(|excerpt| excerpt.line), Some(1));
}

#[gpui::test]
fn a_project_file_that_does_not_decode_is_not_bound_against(cx: &mut TestAppContext) {
    let text = "schema = 1\nextra = 1\n";
    let problem = problem_of("registry-decode", Some(text.as_bytes()), cx);
    let ProjectFileProblem::Decode(findings) = problem else {
        panic!("a decode problem: {problem:?}");
    };
    assert_eq!(findings.text, Arc::from(text));
    let kinds: Vec<(&str, Severity)> = findings
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.kind.0, diagnostic.severity))
        .collect();
    assert_eq!(kinds, [("key-unknown", Severity::Error)]);
    let at = findings
        .diagnostics
        .first()
        .map(|diagnostic| diagnostic.range);
    assert_eq!(
        at.and_then(|range| findings.text.get(range.start..range.end)),
        Some("extra")
    );
}

#[gpui::test]
fn a_project_file_that_cannot_be_read_is_not_bound_against(cx: &mut TestAppContext) {
    let problem = problem_of("registry-unreadable", None, cx);
    let ProjectFileProblem::Unreadable(failure) = problem else {
        panic!("an unreadable file: {problem:?}");
    };
    // ERROR_SHARING_VIOLATION: the file is held by another handle (WU-10).
    assert_eq!(failure.os_code, Some(32));
}

/// A root that `find_project` cannot look up (a path with a `..` segment): the project file
/// is `SearchFailed`, and the registry is built without a project as for a problem.
#[gpui::test]
fn a_root_that_cannot_be_looked_up_is_not_bound_against(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-search-failed");
    let packs = crate::support::frozen_product_place(&scratch);
    let example = example_project(&scratch);
    let Some(name) = example.file_name() else {
        panic!("the copy has a name");
    };
    let root = scratch.root().join("tests").join("..").join(name);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &root, cx);
    let ready = ready(&services, cx);
    assert_eq!(
        *ready.project_file(),
        ProjectFileState::SearchFailed(FindProjectError::ParentSegment)
    );
    hbs_files::fixtures::assert_archived_registry(&ready.snapshot().registry, std_registry());
    scratch.finish();
}
