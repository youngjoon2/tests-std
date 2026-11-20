//! Hand-made fixtures of contracts 15 and 22 (plan C-2): values built by hand, behind the
//! feature `fixtures`. No product path calls them.
//!
//! - The corpus files, embedded: the scenario test files, the byte cases and the diagnostic
//!   cases with their `.diag` references.
//! - `document_<id>()` and `script_<id>()`: the document of a corpus file and the script that
//!   `parse` must give for it, built by hand with [`ScriptBuilder`].
//! - `digest_<id>()`: the digests of the scenario test files.
//! - The corpus of contract 22 (`fixtures/s2/`): the scenario files S1 to S3 and the example
//!   files of design 14 with their documents, scripts and digests, the diagnostic cases, the
//!   quick-fix and format pairs, the byte cases and the error corpus of design 6.9.
//! - The scenario texts of contract 29 (`fixtures/s2/example/tests/suite.hbt`,
//!   `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt`) and the test and command files of the
//!   demo project of contract 30, with their documents, scripts and digests.
//! - [`condition`]: a condition with ranges into its own text, for the conditions that type
//!   files and simulation models hold as strings.
//! - [`token`] and [`line_id`]: where a token of a corpus file stands, for the fixtures of
//!   other crates.
//!
//! Nothing here calls [`parse`](crate::parse) or [`parse_condition`](crate::parse_condition).
//! A helper that is given something it cannot build stops with a `panic!` that names the
//! fixture and the piece that is wrong.

mod builder;
mod corpus;
mod scenarios;
mod stage2;

pub use builder::{
    Check, ScriptBuilder, Source, Written, bare, bytes, call_source, compare, condition,
    condition_of, contains, dut, in_range, integer, line_id, matches, number, occurs, quantity,
    raw, reading, reference, reference_source, text, token, toleranced, word,
};
pub use corpus::{
    DIAG_CASES, DiagCase, TEXT_BOM_CRLF, TEXT_COMMENTS_AND_BLANKS, TEXT_DIGESTS_TESTS,
    TEXT_FAIL_CURRENT, TEXT_FAIL_TEARDOWN, TEXT_FOREIGN_SETPOINT, TEXT_HANGUL_TITLE,
    TEXT_LIMIT_STATIC, TEXT_MIXED_ENDINGS, TEXT_NO_FINAL_NEWLINE, TEXT_NO_VERDICT, TEXT_NOTHING,
    TEXT_PASS, TEXT_PEER_FAULTS, diag_case, digest_fail_current, digest_fail_teardown,
    digest_foreign_setpoint, digest_limit_static, digest_no_verdict, digest_nothing, digest_pass,
    digest_peer_faults, document_comments_and_blanks, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_hangul_title,
    document_limit_static, document_no_final_newline, document_no_verdict, document_nothing,
    document_pass, document_peer_faults, document_primary_value, script_bom_crlf,
    script_comments_and_blanks, script_fail_current, script_fail_teardown, script_foreign_setpoint,
    script_hangul_title, script_limit_static, script_mixed_endings, script_no_final_newline,
    script_no_verdict, script_nothing, script_pass, script_peer_faults, script_primary_value,
};
pub use scenarios::{
    TEXT_DEMO_FAN, TEXT_DEMO_FAN_LIMIT, TEXT_DEMO_SPIN_UP, TEXT_DIGESTS_SCENARIOS, TEXT_PAIR_A,
    TEXT_PAIR_B, TEXT_STREAM_FAULTS, TEXT_SUITE, digest_demo_fan, digest_demo_fan_limit,
    digest_demo_spin_up, digest_pair_a, digest_pair_b, digest_stream_faults, digest_suite,
    document_demo_fan, document_demo_fan_limit, document_demo_spin_up, document_pair_a,
    document_pair_b, document_stream_faults, document_suite, script_demo_fan,
    script_demo_fan_limit, script_demo_spin_up, script_pair_a, script_pair_b, script_stream_faults,
    script_suite,
};
pub use stage2::{
    ERRORS_BOOT_SCRIPT_DIAG, ERRORS_CYCLE_SCRIPT_DIAG, FIX_CASES, FMT_CASES, FixCase, FmtCase,
    S2_DIAG_CASES, TEXT_ARGS_AND_IN_LINES, TEXT_BOOT, TEXT_DIGESTS_TESTS_S2, TEXT_ERRORS_BOOT,
    TEXT_ERRORS_CYCLE, TEXT_FULL_BOM_CRLF, TEXT_POWER, TEXT_S1_BOOT, TEXT_S2_FLASH, TEXT_S3_CYCLE,
    digest_boot, digest_power, digest_s1_boot, digest_s2_flash, digest_s3_cycle, document_boot,
    document_power, document_s1_boot, document_s2_flash, document_s3_cycle, s2_diag_case,
    script_boot, script_power, script_s1_boot, script_s2_flash, script_s3_cycle,
};
