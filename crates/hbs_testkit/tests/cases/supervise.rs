//! `supervise` seen from a test: where the body runs, and the calls it refuses.

use super::support::{LIMITS, assert_holds, panic_message};
use hbs_testkit::{Role, supervise, supervise_alone};
use std::path::Path;

#[test]
fn the_body_runs_in_a_worker_whose_working_folder_is_its_case_folder() {
    let name =
        "cases::supervise::the_body_runs_in_a_worker_whose_working_folder_is_its_case_folder";
    if supervise(name, LIMITS) == Role::Supervisor {
        return;
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap();
    let folder = std::env::current_dir().unwrap();
    assert_eq!(
        folder.parent(),
        Some(workspace.join("target").join("testkit").as_path())
    );
    let folder_name = folder.file_name().unwrap().to_str().unwrap();
    assert!(folder_name.starts_with("case-"), "{folder_name}");
    // The supervisor created the case folder, so the process id in its name is not the worker's.
    assert!(
        !folder_name.starts_with(&format!("case-{}-", std::process::id())),
        "{folder_name}"
    );
}

/// `supervise_alone` has the worker side of `supervise`; who waits for whom is in
/// `src/turns.rs` and `src/supervisor.rs`. Mutations: the alone case runs its body in the test
/// process instead of a worker, or its refusals name `supervise`.
#[test]
fn an_alone_case_runs_its_body_in_a_worker_that_supervises_nothing_else() {
    let name =
        "cases::supervise::an_alone_case_runs_its_body_in_a_worker_that_supervises_nothing_else";
    if supervise_alone(name, LIMITS) == Role::Supervisor {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let folder_name = folder.file_name().unwrap().to_str().unwrap();
    assert!(folder_name.starts_with("case-"), "{folder_name}");
    assert!(
        !folder_name.starts_with(&format!("case-{}-", std::process::id())),
        "{folder_name}"
    );
    let message = panic_message(|| {
        supervise_alone("cases::supervise::some_other_test", LIMITS);
    });
    assert_holds(
        &message,
        &[&format!(
            "supervise_alone(\"cases::supervise::some_other_test\") was called in the worker of {name}"
        )],
    );
}

#[test]
fn a_name_other_than_the_calling_test_is_refused() {
    let message = panic_message(|| {
        supervise("cases::supervise::some_other_test", LIMITS);
    });
    assert_holds(
        &message,
        &[
            "supervise(\"cases::supervise::some_other_test\") was called from test cases::supervise::a_name_other_than_the_calling_test_is_refused",
        ],
    );
}

#[test]
fn a_worker_supervises_nothing_but_its_own_test() {
    let name = "cases::supervise::a_worker_supervises_nothing_but_its_own_test";
    if supervise(name, LIMITS) == Role::Supervisor {
        return;
    }
    let message = panic_message(|| {
        supervise("cases::supervise::some_other_test", LIMITS);
    });
    assert_holds(
        &message,
        &[&format!(
            "supervise(\"cases::supervise::some_other_test\") was called in the worker of {name}"
        )],
    );
    let message = panic_message(|| {
        supervise(name, LIMITS);
    });
    assert_holds(
        &message,
        &[&format!(
            "supervise(\"{name}\") was called twice in its worker"
        )],
    );
}
