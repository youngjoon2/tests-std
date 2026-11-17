//! Regressions for the test supervisor, registered only in transport's suite.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::bounded;
use std::{fs, sync::Barrier};

#[test]
fn occupied_case_names_survive_concurrent_supervised_cases() {
    let root = bounded::case_directory("rpc-tests");
    // Fixed candidates force collisions without waiting for PID/clock reuse.
    // The isolated root keeps this test's occupants separate from real runs.
    let stem = "case-42-0-12345";
    let occupants = ["case-42-0", stem, "case-42-0-12345-1"];
    let bytes = b"\xef\xbb\xbfkept\r\n\0\xff\n";
    for name in occupants {
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join("original.bin"), bytes).unwrap();
    }
    // A file occupying a candidate must also be left untouched.
    fs::write(root.join("case-42-0-12345-2"), bytes).unwrap();
    let barrier = Barrier::new(2);
    let directories = std::thread::scope(|scope| {
        let reserve = || {
            barrier.wait();
            bounded::reserve_directory(&root, stem)
        };
        let first = scope.spawn(reserve);
        let second = scope.spawn(reserve);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_ne!(directories[0], directories[1]);
    for directory in directories {
        assert!(fs::read_dir(&directory).unwrap().next().is_none());
        // Execute a real transport case through the same launch/check/cleanup
        // path as supervise(), not just the directory allocator.
        bounded::run_case(
            "malformed_input_is_visible_and_connection_continues",
            &directory,
        );
        assert!(
            !directory.exists(),
            "successful case must clean its directory"
        );
    }
    let mut names: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    let mut expected: Vec<_> = occupants
        .into_iter()
        .chain(["case-42-0-12345-2"])
        .map(std::ffi::OsString::from)
        .collect();
    expected.sort();
    assert_eq!(names, expected);
    for name in occupants {
        assert_eq!(
            fs::read(root.join(name).join("original.bin")).unwrap(),
            bytes
        );
        assert_eq!(fs::read_dir(root.join(name)).unwrap().count(), 1);
    }
    assert_eq!(fs::read(root.join("case-42-0-12345-2")).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn zero_selected_tests_fail_and_keep_the_failed_case_directory() {
    let root = bounded::case_directory("rpc-tests");
    let directory = bounded::reserve_directory(&root, "no-matching-test");
    let failure = std::panic::catch_unwind(|| {
        bounded::run_case("T040-no-such-libtest-case", &directory);
    })
    .expect_err("exit 0 with zero selected tests must fail the supervisor");
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("did not run exactly once with the expected name"));
    assert!(message.contains("code: Some(0)"));
    assert!(
        directory.is_dir(),
        "failed supervisor must keep its directory"
    );
    assert!(fs::read_dir(&directory).unwrap().next().is_none());
    // This enclosing regression passed, including its expected failure. Only
    // its own freshly created fixture tree is removed, after all assertions.
    fs::remove_dir_all(root).unwrap();
}
