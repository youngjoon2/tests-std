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
        // a segment of a later contract
        "step:1",
        "set_up",
        "tear_down",
    ] {
        assert_eq!(ScopeSeg::parse(text), None, "{text:?}");
    }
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
