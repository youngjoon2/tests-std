//! `Digest`, `ScopeSeg` and `StepRef`.

use std::collections::HashSet;

use hbs_schema::fixtures::digest;
use hbs_schema::{Digest, ScopeSeg, StepRef};
use proptest::prelude::*;

/// 64 lowercase hex digits: `0123456789abcdef` four times.
const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn a_digest_keeps_its_text_form_and_gives_its_hex_part() {
    assert_eq!(HEX.len(), 64);
    let text = format!("sha256:{HEX}");
    let digest = Digest::new(&text).unwrap();
    assert_eq!(digest.as_str(), text);
    assert_eq!(digest.hex(), HEX);
}

#[test]
fn a_text_of_another_shape_is_not_a_digest() {
    let upper = HEX.to_uppercase();
    let short = &HEX[..63];
    let with_g = HEX.replacen('f', "g", 1);
    let cases = [
        String::new(),
        "sha256:".to_owned(),
        // no prefix, another prefix, another spelling of the prefix
        HEX.to_owned(),
        format!("sha1:{HEX}"),
        format!("SHA256:{HEX}"),
        format!("sha256-{HEX}"),
        format!(" sha256:{HEX}"),
        // 63 and 65 digits
        format!("sha256:{short}"),
        format!("sha256:{HEX}0"),
        // digits that are not lowercase hex
        format!("sha256:{upper}"),
        format!("sha256:{with_g}"),
        // something after the digits
        format!("sha256:{HEX} "),
        format!("sha256:{HEX}\n"),
        // 64 bytes that are not 64 hex digits
        format!("sha256:{}", "é".repeat(32)),
    ];
    for text in cases {
        assert_eq!(Digest::new(&text), None, "{text:?}");
    }
}

#[test]
fn digests_are_equal_when_their_text_is() {
    assert_eq!(digest('a'), digest('a'));
    assert_ne!(digest('a'), digest('b'));
    let distinct: HashSet<Digest> = [digest('a'), digest('b'), digest('a')]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 2);
}

#[test]
fn scope_segments_have_their_text_forms() {
    let table = [
        (ScopeSeg::File, "file"),
        (ScopeSeg::Test(1), "test:1"),
        (ScopeSeg::Test(12), "test:12"),
        (ScopeSeg::Test(u32::MAX), "test:4294967295"),
        (ScopeSeg::Setup, "setup"),
        (ScopeSeg::Teardown, "teardown"),
    ];
    for (segment, text) in table {
        assert_eq!(segment.as_text(), text);
        assert_eq!(ScopeSeg::parse(text), Some(segment));
    }
}

/// The segment of a run suite's scope (ADR 0058, `hbs_record.md` record version 5) has its one
/// spelling, and no other spelling reads as it. Catches a suite line whose path is written or
/// read as another segment (`file`), which would put the suite's setup in a test file's scope.
#[test]
fn the_suite_segment_has_its_text_form() {
    assert_eq!(ScopeSeg::Suite.as_text(), "suite");
    assert_eq!(ScopeSeg::parse("suite"), Some(ScopeSeg::Suite));
    for text in ["Suite", "suites", "suite:1", " suite"] {
        assert_eq!(ScopeSeg::parse(text), None, "{text:?}");
    }
}

#[test]
fn only_the_one_spelling_of_a_scope_segment_is_read() {
    for text in [
        "",
        "File",
        "file ",
        " file",
        "tests",
        "test",
        "test:",
        "test:01",
        "test:+1",
        "test:-1",
        "test: 1",
        "test:1 ",
        "test:1.0",
        "test:x",
        "test:4294967296",
        "Test:1",
        "test:1:2",
        "set_up",
        "tear_down",
    ] {
        assert_eq!(ScopeSeg::parse(text), None, "{text:?}");
    }
}

#[test]
fn the_segments_of_contract_14_widened_have_their_text_forms() {
    let table = [
        (ScopeSeg::Step(1), "step:1"),
        (ScopeSeg::Step(12), "step:12"),
        (ScopeSeg::Call(7), "call:7"),
        (ScopeSeg::Call(u32::MAX), "call:4294967295"),
        (ScopeSeg::Iter(1), "iter:1"),
        (ScopeSeg::Iter(30), "iter:30"),
        // Only the shape is read: no step, line or round 0 exists, and the text is still read.
        (ScopeSeg::Step(0), "step:0"),
        (ScopeSeg::Call(0), "call:0"),
        (ScopeSeg::Iter(0), "iter:0"),
    ];
    for (segment, text) in table {
        assert_eq!(segment.as_text(), text);
        assert_eq!(ScopeSeg::parse(text), Some(segment));
    }
}

#[test]
fn only_the_one_spelling_of_a_new_scope_segment_is_read() {
    for text in [
        "step",
        "step:",
        "step:01",
        "step:+1",
        "step:-1",
        "step: 1",
        "step:1 ",
        "Step:1",
        "steps:1",
        "step:4294967296",
        "call",
        "call:",
        "call:007",
        "call:x",
        "Call:7",
        "call:7:1",
        "iter",
        "iter:",
        "iter:1.0",
        "Iter:1",
        "iteration:1",
        // the words of the language are not the segment texts
        "repeat:1",
        "for:1",
        "group:1",
    ] {
        assert_eq!(ScopeSeg::parse(text), None, "{text:?}");
    }
}

#[test]
fn one_number_under_two_segment_kinds_is_two_segments() {
    let kinds = [
        ScopeSeg::Test(3),
        ScopeSeg::Step(3),
        ScopeSeg::Call(3),
        ScopeSeg::Iter(3),
    ];
    let distinct: HashSet<ScopeSeg> = kinds.into_iter().collect();
    assert_eq!(distinct.len(), kinds.len());
    let texts: HashSet<String> = kinds.iter().map(ScopeSeg::as_text).collect();
    assert_eq!(texts.len(), kinds.len());
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_test_segment_is_read_back_from_its_text(ordinal in any::<u32>()) {
        let segment = ScopeSeg::Test(ordinal);
        prop_assert_eq!(segment.as_text(), format!("test:{ordinal}"));
        prop_assert_eq!(ScopeSeg::parse(&segment.as_text()), Some(segment));
    }

    #[test]
    fn a_numbered_segment_is_read_back_from_its_text(number in any::<u32>(), kind in 0_usize..3) {
        let make: [fn(u32) -> ScopeSeg; 3] = [ScopeSeg::Step, ScopeSeg::Call, ScopeSeg::Iter];
        let prefix = ["step", "call", "iter"][kind];
        let segment = make[kind](number);
        prop_assert_eq!(segment.as_text(), format!("{prefix}:{number}"));
        prop_assert_eq!(ScopeSeg::parse(&segment.as_text()), Some(segment));
    }

    #[test]
    fn a_numbered_text_is_a_segment_only_when_it_is_the_text_of_that_segment(
        text in "(test|step|call|iter):[0-9+ -]{0,11}",
    ) {
        if let Some(segment) = ScopeSeg::parse(&text) {
            prop_assert_eq!(segment.as_text(), text);
        }
    }

    #[test]
    fn a_text_is_a_segment_only_when_it_is_the_text_of_that_segment(text in "[a-z:0-9+ ]{0,12}") {
        if let Some(segment) = ScopeSeg::parse(&text) {
            prop_assert_eq!(segment.as_text(), text);
        }
    }
}

#[test]
fn a_step_reference_is_equal_only_with_the_same_file_line_and_path() {
    let reference = StepRef {
        input: digest('a'),
        line: 7,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup],
    };
    assert_eq!(reference, reference.clone());

    let other_file = StepRef {
        input: digest('b'),
        ..reference.clone()
    };
    let other_line = StepRef {
        line: 8,
        ..reference.clone()
    };
    let other_test = StepRef {
        path: vec![ScopeSeg::File, ScopeSeg::Test(2), ScopeSeg::Setup],
        ..reference.clone()
    };
    let body = StepRef {
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
        ..reference.clone()
    };
    let all: HashSet<StepRef> = [
        reference.clone(),
        other_file,
        other_line,
        other_test,
        body,
        reference,
    ]
    .into_iter()
    .collect();
    assert_eq!(all.len(), 5);
}
