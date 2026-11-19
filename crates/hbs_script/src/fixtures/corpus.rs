//! The corpus files of contract 15, embedded, with the hand-built documents and scripts of
//! the files that hold only the stage-1 subset.
//!
//! Line numbers in this file are the 1-based physical lines of the corpus files. They are
//! written by hand next to each declared line; the builder checks every declared token
//! against the text.

use hbs_schema::Digest;
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::fixtures::builder::{ScriptBuilder, Written, compare, in_range, quantity, word};
use crate::{CompareOp, Node, Script};

// The scenario test files: `fixtures/s1/project/tests/`.

pub const TEXT_PASS: &str = include_str!("../../../../fixtures/s1/project/tests/pass.hbt");
pub const TEXT_FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s1/project/tests/fail_current.hbt");
pub const TEXT_FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s1/project/tests/fail_teardown.hbt");
pub const TEXT_LIMIT_STATIC: &str =
    include_str!("../../../../fixtures/s1/project/tests/limit_static.hbt");
pub const TEXT_FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s1/project/tests/foreign_setpoint.hbt");
pub const TEXT_NOTHING: &str = include_str!("../../../../fixtures/s1/project/tests/nothing.hbt");
pub const TEXT_NO_VERDICT: &str =
    include_str!("../../../../fixtures/s1/project/tests/no_verdict.hbt");
pub const TEXT_PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s1/project/tests/peer_faults.hbt");

/// The digest file of the scenario test files: `fixtures/s1/digests/tests.txt`.
pub const TEXT_DIGESTS_TESTS: &str = include_str!("../../../../fixtures/s1/digests/tests.txt");

// The byte cases: `fixtures/s1/script/lossless/`.

/// Starts with a byte order mark; every line ends with CRLF.
pub const TEXT_BOM_CRLF: &str =
    include_str!("../../../../fixtures/s1/script/lossless/bom_crlf.hbt");
/// Lines that end with CRLF and lines that end with LF, mixed.
pub const TEXT_MIXED_ENDINGS: &str =
    include_str!("../../../../fixtures/s1/script/lossless/mixed_endings.hbt");
/// LF lines; the last line has no line ending.
pub const TEXT_NO_FINAL_NEWLINE: &str =
    include_str!("../../../../fixtures/s1/script/lossless/no_final_newline.hbt");
/// A title and a description in Hangul.
pub const TEXT_HANGUL_TITLE: &str =
    include_str!("../../../../fixtures/s1/script/lossless/hangul_title.hbt");
/// Comment lines, trailing comments, blank lines, and `#` inside a title.
pub const TEXT_COMMENTS_AND_BLANKS: &str =
    include_str!("../../../../fixtures/s1/script/lossless/comments_and_blanks.hbt");

/// One case of the diagnostic corpus, `fixtures/s1/script/diag/<name>.hbt` with
/// `<name>.diag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagCase {
    pub name: &'static str,
    /// The `.hbt` file.
    pub text: &'static str,
    /// The `.diag` file: the diagnostics `parse` must give for `text`.
    pub diag: &'static str,
}

/// Every case of the diagnostic corpus.
pub const DIAG_CASES: [DiagCase; 22] = [
    DiagCase {
        name: "version_unknown",
        text: include_str!("../../../../fixtures/s1/script/diag/version_unknown.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/version_unknown.diag"),
    },
    DiagCase {
        name: "title_duplicate",
        text: include_str!("../../../../fixtures/s1/script/diag/title_duplicate.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/title_duplicate.diag"),
    },
    DiagCase {
        name: "section_order",
        text: include_str!("../../../../fixtures/s1/script/diag/section_order.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/section_order.diag"),
    },
    DiagCase {
        name: "unknown_keyword",
        text: include_str!("../../../../fixtures/s1/script/diag/unknown_keyword.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/unknown_keyword.diag"),
    },
    DiagCase {
        name: "number_invalid",
        text: include_str!("../../../../fixtures/s1/script/diag/number_invalid.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/number_invalid.diag"),
    },
    DiagCase {
        name: "line_invalid",
        text: include_str!("../../../../fixtures/s1/script/diag/line_invalid.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/line_invalid.diag"),
    },
    DiagCase {
        name: "tab_in_indent",
        text: include_str!("../../../../fixtures/s1/script/diag/tab_in_indent.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/tab_in_indent.diag"),
    },
    DiagCase {
        name: "tab_in_line",
        text: include_str!("../../../../fixtures/s1/script/diag/tab_in_line.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/tab_in_line.diag"),
    },
    DiagCase {
        name: "space_not_ascii",
        text: include_str!("../../../../fixtures/s1/script/diag/space_not_ascii.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/space_not_ascii.diag"),
    },
    DiagCase {
        name: "quote_not_ascii",
        text: include_str!("../../../../fixtures/s1/script/diag/quote_not_ascii.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/quote_not_ascii.diag"),
    },
    DiagCase {
        name: "conflict_marker",
        text: include_str!("../../../../fixtures/s1/script/diag/conflict_marker.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/conflict_marker.diag"),
    },
    DiagCase {
        name: "indent_not_multiple",
        text: include_str!("../../../../fixtures/s1/script/diag/indent_not_multiple.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/indent_not_multiple.diag"),
    },
    DiagCase {
        name: "indent_jump",
        text: include_str!("../../../../fixtures/s1/script/diag/indent_jump.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/indent_jump.diag"),
    },
    DiagCase {
        name: "orphan_indent",
        text: include_str!("../../../../fixtures/s1/script/diag/orphan_indent.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/orphan_indent.diag"),
    },
    DiagCase {
        name: "child_not_allowed",
        text: include_str!("../../../../fixtures/s1/script/diag/child_not_allowed.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/child_not_allowed.diag"),
    },
    DiagCase {
        name: "not_supported_yet",
        text: include_str!("../../../../fixtures/s1/script/diag/not_supported_yet.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/not_supported_yet.diag"),
    },
    DiagCase {
        name: "broken_head",
        text: include_str!("../../../../fixtures/s1/script/diag/broken_head.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/broken_head.diag"),
    },
    DiagCase {
        name: "later_keywords",
        text: include_str!("../../../../fixtures/s1/script/diag/later_keywords.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/later_keywords.diag"),
    },
    DiagCase {
        name: "vendor_action",
        text: include_str!("../../../../fixtures/s1/script/diag/vendor_action.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/vendor_action.diag"),
    },
    DiagCase {
        name: "bare_source",
        text: include_str!("../../../../fixtures/s1/script/diag/bare_source.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/bare_source.diag"),
    },
    DiagCase {
        name: "primary_value",
        text: include_str!("../../../../fixtures/s1/script/diag/primary_value.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/primary_value.diag"),
    },
    DiagCase {
        name: "number_forms",
        text: include_str!("../../../../fixtures/s1/script/diag/number_forms.hbt"),
        diag: include_str!("../../../../fixtures/s1/script/diag/number_forms.diag"),
    },
];

/// The case of [`DIAG_CASES`] with this name.
pub fn diag_case(name: &str) -> DiagCase {
    match DIAG_CASES.iter().find(|case| case.name == name) {
        Some(case) => *case,
        None => {
            panic!("hbs_script::fixtures::diag_case: the diagnostic corpus has no case `{name}`")
        }
    }
}

// Documents. Each is the hand-built document of an LF file without byte order mark; the two
// byte cases with CRLF or a byte order mark have none, because `document_lf` does not build
// such a document.

pub fn document_pass() -> TextDocument {
    document_lf(TEXT_PASS)
}

pub fn document_fail_current() -> TextDocument {
    document_lf(TEXT_FAIL_CURRENT)
}

pub fn document_fail_teardown() -> TextDocument {
    document_lf(TEXT_FAIL_TEARDOWN)
}

pub fn document_limit_static() -> TextDocument {
    document_lf(TEXT_LIMIT_STATIC)
}

pub fn document_foreign_setpoint() -> TextDocument {
    document_lf(TEXT_FOREIGN_SETPOINT)
}

pub fn document_nothing() -> TextDocument {
    document_lf(TEXT_NOTHING)
}

pub fn document_no_verdict() -> TextDocument {
    document_lf(TEXT_NO_VERDICT)
}

pub fn document_peer_faults() -> TextDocument {
    document_lf(TEXT_PEER_FAULTS)
}

pub fn document_no_final_newline() -> TextDocument {
    document_lf(TEXT_NO_FINAL_NEWLINE)
}

pub fn document_hangul_title() -> TextDocument {
    document_lf(TEXT_HANGUL_TITLE)
}

pub fn document_comments_and_blanks() -> TextDocument {
    document_lf(TEXT_COMMENTS_AND_BLANKS)
}

/// The document of the diagnostic case `primary_value`.
pub fn document_primary_value() -> TextDocument {
    document_lf(diag_case("primary_value").text)
}

// Digests of the scenario test files, as `fixtures/s1/digests/tests.txt` lists them.

pub fn digest_pass() -> Digest {
    digest(
        "digest_pass",
        "sha256:c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e",
    )
}

pub fn digest_fail_current() -> Digest {
    digest(
        "digest_fail_current",
        "sha256:66cf99ca6ebfdf8de40e57e477f62e12cc38f402433fd85a304e0214cdaab7f7",
    )
}

pub fn digest_fail_teardown() -> Digest {
    digest(
        "digest_fail_teardown",
        "sha256:efa591204a3fcf3ec7276b2a057c5e7a0571d28f95942f390c8da2954d1d9a91",
    )
}

pub fn digest_limit_static() -> Digest {
    digest(
        "digest_limit_static",
        "sha256:32c87acebc5c31a8520e33ddc70800e8a895794a7fda15b256d2fdefaa5d5a8b",
    )
}

pub fn digest_foreign_setpoint() -> Digest {
    digest(
        "digest_foreign_setpoint",
        "sha256:67c28bf8bb38f461846a42437adc9edc86e3c2eb023493f5936bed1a77a9cffe",
    )
}

pub fn digest_nothing() -> Digest {
    digest(
        "digest_nothing",
        "sha256:52d487fb407d0b6f81e8146b6d2e78e21352853ea4b31d180c4c530eac23a7f8",
    )
}

pub fn digest_no_verdict() -> Digest {
    digest(
        "digest_no_verdict",
        "sha256:f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755",
    )
}

pub fn digest_peer_faults() -> Digest {
    digest(
        "digest_peer_faults",
        "sha256:b208e109d5900befc2d7627974ac4252c00dad698df840ae5f7c4d1bedf5a572",
    )
}

fn digest(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_script::fixtures::{fixture}: `{text}` is not a digest"),
    }
}

// Scripts of the scenario test files: what `parse(&document_<id>())` must give.

const ABOUT_POWER_ON: &str = "전원을 넣으면 1초 안에 소비 전류가 범위에 들어온다";

fn set_12v_2a(b: &ScriptBuilder, line: usize) -> Node {
    b.action(
        line,
        "main",
        "set",
        vec![
            ("voltage", quantity("12V", 12, 0, "V")),
            ("limit", quantity("2A", 2, 0, "A")),
        ],
        Vec::new(),
    )
}

fn main_on(b: &ScriptBuilder, line: usize, children: Vec<Node>) -> Node {
    b.action(line, "main", "on", Vec::new(), children)
}

fn main_off(b: &ScriptBuilder, line: usize) -> Node {
    b.action(line, "main", "off", Vec::new(), Vec::new())
}

fn output_is(b: &ScriptBuilder, line: usize, op: CompareOp, state: &str) -> Node {
    b.expect_line(line, &["main", "output"], compare(op, word(state)))
}

/// The test of `pass.hbt`: twelve lines from the `test` line at `first`. `low` is the lower
/// end of the current range of its `expect` line.
fn power_on_test(b: &ScriptBuilder, first: usize, title: &str, low: Written) -> Node {
    b.test(
        first,
        title,
        vec![
            b.about(first + 1, ABOUT_POWER_ON),
            b.setup(first + 2, vec![set_12v_2a(b, first + 3)]),
            main_on(
                b,
                first + 4,
                vec![b.within(
                    first + 5,
                    quantity("1 s", 1, 0, "s"),
                    vec![
                        b.expect_line(
                            first + 6,
                            &["main", "current"],
                            in_range(low, quantity("0.5 A", 5, 1, "A")),
                        ),
                        b.always_line(
                            first + 7,
                            &["main", "voltage"],
                            in_range(quantity("11 V", 11, 0, "V"), quantity("13 V", 13, 0, "V")),
                        ),
                    ],
                )],
            ),
            b.wait(first + 8, quantity("100 ms", 100, 0, "ms")),
            output_is(b, first + 9, CompareOp::Eq, "on"),
            b.teardown(first + 10, vec![main_off(b, first + 11)]),
        ],
    )
}

pub fn script_pass() -> Script {
    let document = document_pass();
    let b = ScriptBuilder::new("script_pass", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        power_on_test(
            &b,
            3,
            "Power on draws nominal current",
            quantity("0.1 A", 1, 1, "A"),
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_fail_current() -> Script {
    let document = document_fail_current();
    let b = ScriptBuilder::new("script_fail_current", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        power_on_test(
            &b,
            3,
            "Power on draws high current",
            quantity("0.4 A", 4, 1, "A"),
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_fail_teardown() -> Script {
    let document = document_fail_teardown();
    let b = ScriptBuilder::new("script_fail_teardown", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Current is in range from the first sample",
            vec![
                b.setup(4, vec![set_12v_2a(&b, 5)]),
                main_on(
                    &b,
                    6,
                    vec![b.within(
                        7,
                        quantity("1 s", 1, 0, "s"),
                        vec![b.always_line(
                            8,
                            &["main", "current"],
                            in_range(quantity("0.1 A", 1, 1, "A"), quantity("0.5 A", 5, 1, "A")),
                        )],
                    )],
                ),
                b.teardown(9, vec![main_off(&b, 10)]),
            ],
        ),
        power_on_test(
            &b,
            12,
            "Power on draws nominal current after a failed test",
            quantity("0.1 A", 1, 1, "A"),
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_limit_static() -> Script {
    let document = document_limit_static();
    let b = ScriptBuilder::new("script_limit_static", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Setpoint above the rail maximum is refused",
            vec![b.setup(
                4,
                vec![b.action(
                    5,
                    "main",
                    "set",
                    vec![
                        ("voltage", quantity("20V", 20, 0, "V")),
                        ("limit", quantity("2A", 2, 0, "A")),
                    ],
                    Vec::new(),
                )],
            )],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_foreign_setpoint() -> Script {
    let document = document_foreign_setpoint();
    let b = ScriptBuilder::new("script_foreign_setpoint", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Output stays off when the setpoint is foreign",
            vec![
                main_on(&b, 4, Vec::new()),
                b.teardown(
                    5,
                    vec![output_is(&b, 6, CompareOp::Eq, "off"), main_off(&b, 7)],
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// One `uses` line and a comment: no test, and no indented line.
pub fn script_nothing() -> Script {
    let document = document_nothing();
    let b = ScriptBuilder::new("script_nothing", &document);
    let nodes = vec![b.uses(1, "supply", "main", &[])];
    b.finish(nodes, None)
}

pub fn script_no_verdict() -> Script {
    let document = document_no_verdict();
    let b = ScriptBuilder::new("script_no_verdict", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Output switches without a check",
            vec![
                b.setup(
                    4,
                    vec![b.action(
                        5,
                        "main",
                        "set",
                        vec![
                            ("voltage", quantity("5V", 5, 0, "V")),
                            ("limit", quantity("2A", 2, 0, "A")),
                        ],
                        Vec::new(),
                    )],
                ),
                main_on(&b, 6, Vec::new()),
                b.wait(7, quantity("100 ms", 100, 0, "ms")),
                b.teardown(8, vec![main_off(&b, 9)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_peer_faults() -> Script {
    let document = document_peer_faults();
    let b = ScriptBuilder::new("script_peer_faults", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Output is switched on and left on",
            vec![
                b.setup(4, vec![set_12v_2a(&b, 5)]),
                main_on(&b, 6, Vec::new()),
            ],
        ),
        b.test(8, "Device rejects a setting", vec![set_12v_2a(&b, 9)]),
        b.test(11, "Device fails a setting", vec![set_12v_2a(&b, 12)]),
        b.test(14, "Request is not sent", vec![set_12v_2a(&b, 15)]),
        b.test(17, "Adapter rejects a request", vec![set_12v_2a(&b, 18)]),
        b.test(
            20,
            "Outcome of switching off is not known",
            vec![main_off(&b, 21)],
        ),
        b.test(
            23,
            "Connection fails while switching off",
            vec![main_off(&b, 24)],
        ),
        b.test(
            26,
            "Reading has an origin this version does not know",
            vec![output_is(&b, 27, CompareOp::Eq, "on")],
        ),
        b.test(
            29,
            "Reading has a value outside its type",
            vec![output_is(&b, 30, CompareOp::Eq, "on")],
        ),
        b.test(
            32,
            "Reading has no earlier time bound",
            vec![output_is(&b, 33, CompareOp::Eq, "on")],
        ),
    ];
    b.finish(nodes, Some(2))
}

// Scripts of the byte cases.

/// What `parse` must give for `bom_crlf.hbt`. `document` is the document of
/// [`TEXT_BOM_CRLF`]: this crate cannot build it by hand, so the caller gives it.
pub fn script_bom_crlf(document: &TextDocument) -> Script {
    let b = ScriptBuilder::new("script_bom_crlf", document);
    let nodes = vec![
        b.version(1, 1),
        b.uses(2, "supply", "main", &["protection"]),
        b.test(
            4,
            "Output switches on",
            vec![
                main_on(&b, 5, Vec::new()),
                output_is(&b, 6, CompareOp::Eq, "on"),
                b.teardown(7, vec![main_off(&b, 8)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// What `parse` must give for `mixed_endings.hbt`. `document` is the document of
/// [`TEXT_MIXED_ENDINGS`]: this crate cannot build it by hand, so the caller gives it.
pub fn script_mixed_endings(document: &TextDocument) -> Script {
    let b = ScriptBuilder::new("script_mixed_endings", document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Voltage settles after a delay",
            vec![
                b.setup(4, vec![set_12v_2a(&b, 5)]),
                main_on(
                    &b,
                    6,
                    vec![b.within_forms(
                        7,
                        Some(quantity("100 ms", 100, 0, "ms")),
                        quantity("1 s", 1, 0, "s"),
                        true,
                        vec![b.always_line(
                            8,
                            &["main", "voltage"],
                            compare(CompareOp::Ge, quantity("11.5 V", 115, 1, "V")),
                        )],
                    )],
                ),
                b.teardown(9, vec![main_off(&b, 10)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_no_final_newline() -> Script {
    let document = document_no_final_newline();
    let b = ScriptBuilder::new("script_no_final_newline", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Output switches on",
            vec![
                main_on(&b, 4, Vec::new()),
                b.wait(5, quantity("0.5 s", 5, 1, "s")),
                b.teardown(6, vec![main_off(&b, 7)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_hangul_title() -> Script {
    let document = document_hangul_title();
    let b = ScriptBuilder::new("script_hangul_title", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "전원을 켜면 출력이 켜진다",
            vec![
                b.about(4, "출력 상태를 한 번 읽어 확인한다"),
                main_on(&b, 5, Vec::new()),
                output_is(&b, 6, CompareOp::Ne, "off"),
                b.teardown(7, vec![main_off(&b, 8)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The title and the description hold a `#`: on those lines it is a letter. The first
/// indented line of the file is the comment of line 4; it sets the unit.
pub fn script_comments_and_blanks() -> Script {
    let document = document_comments_and_blanks();
    let b = ScriptBuilder::new("script_comments_and_blanks", &document);
    let nodes = vec![
        b.uses(2, "supply", "main", &[]),
        b.test(
            5,
            "Comments and blank lines # in a title the mark is a letter",
            vec![
                b.about(6, "first line # also a letter here"),
                main_on(
                    &b,
                    9,
                    vec![b.within(
                        11,
                        quantity("1 s", 1, 0, "s"),
                        vec![b.expect_line(
                            13,
                            &["main", "current"],
                            compare(CompareOp::Lt, quantity("0.5 A", 5, 1, "A")),
                        )],
                    )],
                ),
                b.teardown(15, vec![main_off(&b, 16)]),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

/// The diagnostic case `primary_value`: three actions with one unnamed leading value. The
/// lines are typed and the case has no diagnostic.
pub fn script_primary_value() -> Script {
    let document = document_primary_value();
    let b = ScriptBuilder::new("script_primary_value", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Unnamed leading value",
            vec![
                b.action_primary(
                    4,
                    "main",
                    "set",
                    quantity("12V", 12, 0, "V"),
                    vec![("limit", quantity("2A", 2, 0, "A"))],
                    Vec::new(),
                ),
                b.action_primary(
                    5,
                    "main",
                    "set",
                    quantity("12 V", 12, 0, "V"),
                    vec![("limit", quantity("2 A", 2, 0, "A"))],
                    Vec::new(),
                ),
                b.action_primary(6, "main", "on", word("fast"), Vec::new(), Vec::new()),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}
