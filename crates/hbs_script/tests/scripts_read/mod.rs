//! `parse` on the corpus files that hold only the stage-1 subset gives exactly the
//! hand-built script of each file (contract 15, section 13): every node, range, number, unit
//! and name, no diagnostic, and the indentation unit. The two byte cases with CRLF or a byte
//! order mark are read from their real bytes in the module `lossless`.

use hbs_script::fixtures::{
    document_comments_and_blanks, document_fail_current, document_fail_teardown,
    document_foreign_setpoint, document_hangul_title, document_limit_static,
    document_no_final_newline, document_no_verdict, document_nothing, document_pass,
    document_peer_faults, document_primary_value, script_comments_and_blanks, script_fail_current,
    script_fail_teardown, script_foreign_setpoint, script_hangul_title, script_limit_static,
    script_no_final_newline, script_no_verdict, script_nothing, script_pass, script_peer_faults,
    script_primary_value,
};
use hbs_script::parse;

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

/// The same bytes give the same script (contract 15, section 8 number 8).
#[test]
fn reading_twice_gives_the_same_script() {
    let document = document_peer_faults();
    assert_eq!(parse(&document), parse(&document));
}
