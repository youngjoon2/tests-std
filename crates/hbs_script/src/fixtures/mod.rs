//! Hand-made fixtures of contract 15 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - The corpus files, embedded: the scenario test files, the byte cases and the diagnostic
//!   cases with their `.diag` references.
//! - `document_<id>()` and `script_<id>()`: the document of a corpus file and the script that
//!   `parse` must give for it, built by hand with [`ScriptBuilder`].
//! - `digest_<id>()`: the digests of the scenario test files.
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

pub use builder::{
    Check, ScriptBuilder, Written, compare, condition, in_range, line_id, number, quantity, token,
    word,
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
