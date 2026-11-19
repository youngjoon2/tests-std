//! The scenario test files (`fixtures/s1/project/tests/`) and their digest file: the byte
//! properties the contract fixes, the texts the plan prints, and the line numbers that the
//! plan, record and transcript fixtures of the later contracts cite.

use hbs_schema::Digest;
use hbs_script::fixtures::{
    TEXT_DIGESTS_TESTS, TEXT_FAIL_CURRENT, TEXT_FAIL_TEARDOWN, TEXT_FOREIGN_SETPOINT,
    TEXT_LIMIT_STATIC, TEXT_NO_VERDICT, TEXT_NOTHING, TEXT_PASS, TEXT_PEER_FAULTS,
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_nothing, digest_pass, digest_peer_faults,
};

use crate::support::lines;

/// Each file with its id and its number of lines, counted by hand.
const FILES: [(&str, &str, usize); 8] = [
    ("pass", TEXT_PASS, 14),
    ("fail_current", TEXT_FAIL_CURRENT, 14),
    ("fail_teardown", TEXT_FAIL_TEARDOWN, 23),
    ("limit_static", TEXT_LIMIT_STATIC, 5),
    ("foreign_setpoint", TEXT_FOREIGN_SETPOINT, 7),
    ("nothing", TEXT_NOTHING, 2),
    ("no_verdict", TEXT_NO_VERDICT, 9),
    ("peer_faults", TEXT_PEER_FAULTS, 33),
];

#[test]
fn every_file_is_lf_text_without_byte_order_mark_that_ends_with_one_line_feed() {
    for (id, text, _) in FILES {
        assert!(!text.starts_with('\u{feff}'), "{id}: byte order mark");
        assert!(!text.contains('\r'), "{id}: carriage return");
        assert!(text.ends_with('\n'), "{id}: no final line feed");
        assert!(!text.ends_with("\n\n"), "{id}: blank line at the end");
    }
}

#[test]
fn every_file_is_indented_by_two_spaces_and_has_no_tab_and_no_trailing_space() {
    for (id, text, _) in FILES {
        assert!(!text.contains('\t'), "{id}: tab");
        for (line, number) in lines(text).into_iter().zip(1..) {
            assert!(!line.ends_with(' '), "{id}:{number}: trailing space");
            let indentation = line.len() - line.trim_start_matches(' ').len();
            assert_eq!(indentation % 2, 0, "{id}:{number}: indentation");
            assert!(indentation <= 6, "{id}:{number}: deeper than three levels");
        }
    }
}

#[test]
fn every_file_has_its_number_of_lines() {
    for (id, text, count) in FILES {
        assert_eq!(lines(text).len(), count, "{id}");
    }
}

#[test]
fn every_file_starts_with_the_one_role_of_the_slice() {
    for (id, text, _) in FILES {
        assert_eq!(lines(text)[0], "uses supply main", "{id}");
    }
}

/// Plan 1.3 prints this file. The line numbers the timelines use follow from it.
#[test]
fn pass_is_the_text_of_the_plan() {
    let expected = [
        "uses supply main",
        "",
        "test Power on draws nominal current",
        "  about 전원을 넣으면 1초 안에 소비 전류가 범위에 들어온다",
        "  setup",
        "    main.set voltage=12V limit=2A",
        "  main.on",
        "    within 1 s",
        "      expect main.current in 0.1 A .. 0.5 A",
        "      always main.voltage in 11 V .. 13 V",
        "  wait 100 ms",
        "  expect main.output == on",
        "  teardown",
        "    main.off",
    ];
    assert_eq!(lines(TEXT_PASS), expected);
    assert_eq!(TEXT_PASS.len(), 352);
}

/// Plan 1.3: the same file as `pass` with the title changed and the range `0.4 A .. 0.5 A`.
#[test]
fn fail_current_differs_from_pass_in_the_title_and_the_lower_end_of_the_range() {
    let pass = lines(TEXT_PASS);
    let fail = lines(TEXT_FAIL_CURRENT);
    let differing: Vec<usize> = (0..pass.len())
        .filter(|index| pass[*index] != fail[*index])
        .map(|index| index + 1)
        .collect();
    assert_eq!(differing, [3, 9]);
    assert_eq!(fail[2], "test Power on draws high current");
    assert_eq!(fail[8], "      expect main.current in 0.4 A .. 0.5 A");
}

/// Plan 1.3: two tests. The first holds one `always` on the current; the second is the whole
/// test of `pass` under another title.
#[test]
fn fail_teardown_is_a_failing_test_and_then_the_test_of_pass() {
    let text = lines(TEXT_FAIL_TEARDOWN);
    let first = [
        "test Current is in range from the first sample",
        "  setup",
        "    main.set voltage=12V limit=2A",
        "  main.on",
        "    within 1 s",
        "      always main.current in 0.1 A .. 0.5 A",
        "  teardown",
        "    main.off",
        "",
    ];
    assert_eq!(text[2..11], first);
    assert_eq!(
        text[11],
        "test Power on draws nominal current after a failed test"
    );
    // Lines 13 to 23 are lines 4 to 14 of `pass`.
    assert_eq!(text[12..], lines(TEXT_PASS)[3..]);
}

/// Plan 1.3: one test whose setup holds `main.set voltage=20V limit=2A`.
#[test]
fn limit_static_sets_twenty_volts_in_setup_and_does_nothing_else() {
    let expected = [
        "uses supply main",
        "",
        "test Setpoint above the rail maximum is refused",
        "  setup",
        "    main.set voltage=20V limit=2A",
    ];
    assert_eq!(lines(TEXT_LIMIT_STATIC), expected);
}

/// Plan 1.3 prints this file.
#[test]
fn foreign_setpoint_is_the_text_of_the_plan() {
    let expected = [
        "uses supply main",
        "",
        "test Output stays off when the setpoint is foreign",
        "  main.on",
        "  teardown",
        "    expect main.output == off",
        "    main.off",
    ];
    assert_eq!(lines(TEXT_FOREIGN_SETPOINT), expected);
}

/// Plan 1.3: `uses supply main` and one comment line, no `test`.
#[test]
fn nothing_holds_the_uses_line_and_one_comment() {
    assert_eq!(
        lines(TEXT_NOTHING),
        ["uses supply main", "# This file has no test."]
    );
}

/// Plan 1.3 prints this file.
#[test]
fn no_verdict_is_the_text_of_the_plan() {
    let expected = [
        "uses supply main",
        "",
        "test Output switches without a check",
        "  setup",
        "    main.set voltage=5V limit=2A",
        "  main.on",
        "  wait 100 ms",
        "  teardown",
        "    main.off",
    ];
    assert_eq!(lines(TEXT_NO_VERDICT), expected);
}

/// Plan 1.3: several short tests. Each test holds one line that the replay peer answers with
/// one fault, so that one fault ends one test and the next test still runs.
#[test]
fn peer_faults_is_ten_tests_and_nine_of_them_hold_one_line() {
    let text = lines(TEXT_PEER_FAULTS);
    let tests: Vec<(usize, &str)> = text
        .iter()
        .zip(1..)
        .filter(|(line, _)| line.starts_with("test "))
        .map(|(line, number)| (number, &line[5..]))
        .collect();
    let expected = [
        (3, "Output is switched on and left on"),
        (8, "Device rejects a setting"),
        (11, "Device fails a setting"),
        (14, "Request is not sent"),
        (17, "Adapter rejects a request"),
        (20, "Outcome of switching off is not known"),
        (23, "Connection fails while switching off"),
        (26, "Reading has an origin this version does not know"),
        (29, "Reading has a value outside its type"),
        (32, "Reading has no earlier time bound"),
    ];
    assert_eq!(tests, expected);
    assert_eq!(
        text[3..6],
        ["  setup", "    main.set voltage=12V limit=2A", "  main.on"]
    );
    // The line of each later test, and the blank line after it.
    let bodies = [
        (9, "  main.set voltage=12V limit=2A"),
        (12, "  main.set voltage=12V limit=2A"),
        (15, "  main.set voltage=12V limit=2A"),
        (18, "  main.set voltage=12V limit=2A"),
        (21, "  main.off"),
        (24, "  main.off"),
        (27, "  expect main.output == on"),
        (30, "  expect main.output == on"),
        (33, "  expect main.output == on"),
    ];
    for (number, line) in bodies {
        assert_eq!(text[number - 1], line, "line {number}");
        assert_eq!(
            text.get(number).copied().unwrap_or(""),
            "",
            "line {number} + 1"
        );
    }
    // No test of this file has a teardown: a fault is followed by the next test at once.
    assert!(text.iter().all(|line| line.trim() != "teardown"));
}

#[test]
fn no_title_is_used_twice_in_a_file() {
    for (id, text, _) in FILES {
        let titles: Vec<&str> = lines(text)
            .into_iter()
            .filter(|line| line.starts_with("test "))
            .collect();
        for (index, title) in titles.iter().enumerate() {
            assert!(!titles[index + 1..].contains(title), "{id}: {title}");
        }
    }
}

/// `fixtures/s1/digests/tests.txt`: the version line, then one line per file,
/// `sha256:<64 hex>`, two spaces, the path from the root of the repository.
#[test]
fn the_digest_file_lists_the_eight_files_with_the_digests_of_the_fixtures() {
    let fixtures = [
        ("pass", digest_pass()),
        ("fail_current", digest_fail_current()),
        ("fail_teardown", digest_fail_teardown()),
        ("limit_static", digest_limit_static()),
        ("foreign_setpoint", digest_foreign_setpoint()),
        ("nothing", digest_nothing()),
        ("no_verdict", digest_no_verdict()),
        ("peer_faults", digest_peer_faults()),
    ];
    assert!(!TEXT_DIGESTS_TESTS.contains('\r'));
    assert!(TEXT_DIGESTS_TESTS.ends_with('\n'));
    let listed = lines(TEXT_DIGESTS_TESTS);
    assert_eq!(listed[0], "hbs-digests 1");
    assert_eq!(listed.len(), 1 + fixtures.len());
    for (line, (id, fixture)) in listed[1..].iter().zip(&fixtures) {
        let (digest, path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
        assert_eq!(path, format!("fixtures/s1/project/tests/{id}.hbt"));
        assert_eq!(Digest::new(digest).as_ref(), Some(fixture), "{id}");
    }
}

/// Eight files, eight digests: a digest copied to the wrong file shows here.
#[test]
fn no_two_files_have_the_same_text_or_the_same_digest() {
    let digests = [
        digest_pass(),
        digest_fail_current(),
        digest_fail_teardown(),
        digest_limit_static(),
        digest_foreign_setpoint(),
        digest_nothing(),
        digest_no_verdict(),
        digest_peer_faults(),
    ];
    for index in 0..FILES.len() {
        for other in index + 1..FILES.len() {
            assert_ne!(FILES[index].1, FILES[other].1);
            assert_ne!(digests[index], digests[other]);
        }
    }
}
