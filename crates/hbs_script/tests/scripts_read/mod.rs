//! `parse` on the corpus files gives exactly the hand-built script of each file: every node,
//! range, number, unit, name and decoded value, no diagnostic, and the indentation unit. The
//! files of contract 15 hold only its subset (section 13); the files of contract 22 are the
//! scenarios S1 to S3 of design 6.11 and the example of design 14 (sections 27.2 and 29). The
//! byte cases with CRLF or a byte order mark are read from their real bytes in the module
//! `lossless`. A document of ten thousand lines reads without a finding and with the nodes it
//! is made of (section 29; the time is not asserted).

use hbs_script::fixtures::{
    TEXT_S3_CYCLE, document_boot, document_comments_and_blanks, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_hangul_title,
    document_limit_static, document_no_final_newline, document_no_verdict, document_nothing,
    document_pass, document_peer_faults, document_power, document_primary_value, document_s1_boot,
    document_s2_flash, document_s3_cycle, script_boot, script_comments_and_blanks,
    script_fail_current, script_fail_teardown, script_foreign_setpoint, script_hangul_title,
    script_limit_static, script_no_final_newline, script_no_verdict, script_nothing, script_pass,
    script_peer_faults, script_power, script_primary_value, script_s1_boot, script_s2_flash,
    script_s3_cycle,
};
use hbs_script::{Node, NodeKind, parse};
use hbs_text::fixtures::document_lf;

use crate::support::{lines, nodes};

#[test]
fn every_scenario_test_file_reads_as_its_script() {
    let cases = [
        ("pass", document_pass(), script_pass()),
        (
            "fail_current",
            document_fail_current(),
            script_fail_current(),
        ),
        (
            "fail_teardown",
            document_fail_teardown(),
            script_fail_teardown(),
        ),
        (
            "limit_static",
            document_limit_static(),
            script_limit_static(),
        ),
        (
            "foreign_setpoint",
            document_foreign_setpoint(),
            script_foreign_setpoint(),
        ),
        ("nothing", document_nothing(), script_nothing()),
        ("no_verdict", document_no_verdict(), script_no_verdict()),
        ("peer_faults", document_peer_faults(), script_peer_faults()),
    ];
    for (id, document, expected) in cases {
        assert_eq!(parse(&document), expected, "{id}");
    }
}

#[test]
fn the_lf_byte_cases_and_primary_value_read_as_their_scripts() {
    let cases = [
        (
            "no_final_newline",
            document_no_final_newline(),
            script_no_final_newline(),
        ),
        (
            "hangul_title",
            document_hangul_title(),
            script_hangul_title(),
        ),
        (
            "comments_and_blanks",
            document_comments_and_blanks(),
            script_comments_and_blanks(),
        ),
        (
            "primary_value",
            document_primary_value(),
            script_primary_value(),
        ),
    ];
    for (id, document, expected) in cases {
        assert_eq!(parse(&document), expected, "{id}");
    }
}

/// Section 29: the scenarios S1 to S3 and the two files of design 14 read as their hand-built
/// scripts of the whole grammar, without a finding.
#[test]
fn every_file_of_contract_22_reads_as_its_script() {
    let cases = [
        ("s1_boot", document_s1_boot(), script_s1_boot()),
        ("s2_flash", document_s2_flash(), script_s2_flash()),
        ("s3_cycle", document_s3_cycle(), script_s3_cycle()),
        ("boot", document_boot(), script_boot()),
        ("power", document_power(), script_power()),
    ];
    for (id, document, expected) in cases {
        let script = parse(&document);
        assert!(
            script.diagnostics.is_empty(),
            "{id}: {:?}",
            script.diagnostics
        );
        assert_eq!(script, expected, "{id}");
    }
}

/// The same bytes give the same script (contract 15, section 8 number 8).
#[test]
fn reading_twice_gives_the_same_script() {
    let document = document_peer_faults();
    assert_eq!(parse(&document), parse(&document));
    let document = document_s3_cycle();
    assert_eq!(parse(&document), parse(&document));
}

/// Section 29 (ACC-2.1 without the command line): the test of S3 (lines 12 to 31) five
/// hundred times, each with a numbered title, is a document of ten thousand lines. It reads
/// without a finding, with one test per copy and as many nodes per copy as the hand-built
/// script of S3 holds in its test. The time is not asserted: a pure crate reads no clock.
#[test]
fn a_document_of_ten_thousand_lines_reads_without_a_finding() {
    const COPIES: usize = 500;
    let block = &lines(TEXT_S3_CYCLE)[11..31];
    assert_eq!(block[0], "test Power-cycle regression");
    let mut text = String::new();
    for copy in 1..=COPIES {
        text.push_str(&format!("{} {copy}\n", block[0]));
        for line in &block[1..] {
            text.push_str(line);
            text.push('\n');
        }
    }
    let document = document_lf(&text);
    assert_eq!(document.lines().len(), 10_000);
    let script = parse(&document);
    assert!(script.diagnostics.is_empty());
    assert_eq!(script.indent_unit, Some(2));
    assert_eq!(script.nodes.len(), COPIES);
    fn subtree(node: &Node) -> usize {
        1 + node.children.iter().map(subtree).sum::<usize>()
    }
    let hand_built = script_s3_cycle();
    let test = &hand_built.nodes[3];
    assert!(matches!(test.kind, NodeKind::Test(_)));
    // Counted by hand on S3: the test, `about`, `tags`, `duts`, the four lines of `setup`,
    // the five lines of the loop, and the four lines of `teardown`.
    let per_copy = subtree(test);
    assert_eq!(per_copy, 17);
    assert_eq!(nodes(&script).len(), COPIES * per_copy);
    for (copy, test) in script.nodes.iter().enumerate() {
        let NodeKind::Test(title) = &test.kind else {
            panic!("copy {copy} does not start with a test: {test:?}");
        };
        assert_eq!(title.value, format!("Power-cycle regression {}", copy + 1));
    }
}
