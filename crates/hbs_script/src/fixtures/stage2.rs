//! The corpus of contract 22 (`fixtures/s2/`), embedded, with the hand-built documents and
//! scripts of the five scenario and example files.
//!
//! The scripts are what `parse` must give once it reads the whole grammar (package S2-N4a).
//! The stage-1 parser does not give them yet: these files hold forms of contract 22. Line
//! numbers are the 1-based physical lines of the files; the builder checks every declared
//! token against the text.

use hbs_schema::{Digest, Name};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::fixtures::builder::{
    ScriptBuilder, compare, contains, dut, in_range, integer, number, occurs, quantity, reading,
    reference, text, word,
};
use crate::fixtures::corpus::DiagCase;
use crate::{CompareOp, Node, ParamType, Radix, Script};

// The scenario files S1 to S3 of design 6.11 and the example of design 14:
// `fixtures/s2/example/`.

/// S1 of design 6.11.
pub const TEXT_S1_BOOT: &str = include_str!("../../../../fixtures/s2/example/tests/s1_boot.hbt");
/// S2 of design 6.11.
pub const TEXT_S2_FLASH: &str = include_str!("../../../../fixtures/s2/example/tests/s2_flash.hbt");
/// S3 of design 6.11.
pub const TEXT_S3_CYCLE: &str = include_str!("../../../../fixtures/s2/example/tests/s3_cycle.hbt");
/// The test of design 14.
pub const TEXT_BOOT: &str = include_str!("../../../../fixtures/s2/example/tests/boot.hbt");
/// The user command of design 14.
pub const TEXT_POWER: &str = include_str!("../../../../fixtures/s2/example/commands/power.hbt");

/// The digest file of the five files above: `fixtures/s2/digests/tests.txt`.
pub const TEXT_DIGESTS_TESTS_S2: &str = include_str!("../../../../fixtures/s2/digests/tests.txt");

// The byte cases: `fixtures/s2/script/lossless/`.

/// The text of S3 with a byte order mark and CRLF at the end of every line.
pub const TEXT_FULL_BOM_CRLF: &str =
    include_str!("../../../../fixtures/s2/script/lossless/full_bom_crlf.hbt");
/// The two examples of design 6.8 with argument lines and `in` lines, mixed line endings.
pub const TEXT_ARGS_AND_IN_LINES: &str =
    include_str!("../../../../fixtures/s2/script/lossless/args_and_in_lines.hbt");

// The error corpus of design 6.9: `fixtures/s2/errors/`.

/// The file of the error corpus with the `boot.hbt` lines of design 6.9.
pub const TEXT_ERRORS_BOOT: &str = include_str!("../../../../fixtures/s2/errors/boot.hbt");
/// The file of the error corpus with the `cycle.hbt` line of design 6.9.
pub const TEXT_ERRORS_CYCLE: &str = include_str!("../../../../fixtures/s2/errors/cycle.hbt");

/// The lines of layer `syntax` and `structure` that `parse` must give for
/// [`TEXT_ERRORS_BOOT`], in the `.diag` form. The file `fixtures/s2/errors/boot.diag` of
/// contract 25 holds them among its lines.
pub const ERRORS_BOOT_SCRIPT_DIAG: &str = "hbs-diag 1\n\
14:11 error syntax tab-in-line 348..349\n\
16:3 warning structure window-not-attached 384..394\n\
20:7 error structure orphan-indent 471..504\n";

/// The lines of layer `syntax` and `structure` for [`TEXT_ERRORS_CYCLE`]: none.
pub const ERRORS_CYCLE_SCRIPT_DIAG: &str = "hbs-diag 1\n";

/// Every case of the diagnostic corpus of contract 22, `fixtures/s2/script/diag/`: one per
/// kind of `hbs_script.md` 20, then the four cases that hold several forms. The cases of the two
/// kinds of package FX-ASK1 are `fixtures/s9/operator/diag/`.
pub const S2_DIAG_CASES: [DiagCase; 35] = [
    s2_case(
        "version_unknown",
        include_str!("../../../../fixtures/s2/script/diag/version_unknown.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/version_unknown.diag"),
    ),
    s2_case(
        "title_duplicate",
        include_str!("../../../../fixtures/s2/script/diag/title_duplicate.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/title_duplicate.diag"),
    ),
    s2_case(
        "section_order",
        include_str!("../../../../fixtures/s2/script/diag/section_order.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/section_order.diag"),
    ),
    s2_case(
        "unknown_keyword",
        include_str!("../../../../fixtures/s2/script/diag/unknown_keyword.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/unknown_keyword.diag"),
    ),
    s2_case(
        "number_invalid",
        include_str!("../../../../fixtures/s2/script/diag/number_invalid.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/number_invalid.diag"),
    ),
    s2_case(
        "line_invalid",
        include_str!("../../../../fixtures/s2/script/diag/line_invalid.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/line_invalid.diag"),
    ),
    s2_case(
        "tab_in_indent",
        include_str!("../../../../fixtures/s2/script/diag/tab_in_indent.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/tab_in_indent.diag"),
    ),
    s2_case(
        "tab_in_line",
        include_str!("../../../../fixtures/s2/script/diag/tab_in_line.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/tab_in_line.diag"),
    ),
    s2_case(
        "space_not_ascii",
        include_str!("../../../../fixtures/s2/script/diag/space_not_ascii.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/space_not_ascii.diag"),
    ),
    s2_case(
        "quote_not_ascii",
        include_str!("../../../../fixtures/s2/script/diag/quote_not_ascii.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/quote_not_ascii.diag"),
    ),
    s2_case(
        "conflict_marker",
        include_str!("../../../../fixtures/s2/script/diag/conflict_marker.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/conflict_marker.diag"),
    ),
    s2_case(
        "indent_not_multiple",
        include_str!("../../../../fixtures/s2/script/diag/indent_not_multiple.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/indent_not_multiple.diag"),
    ),
    s2_case(
        "indent_jump",
        include_str!("../../../../fixtures/s2/script/diag/indent_jump.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/indent_jump.diag"),
    ),
    s2_case(
        "orphan_indent",
        include_str!("../../../../fixtures/s2/script/diag/orphan_indent.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/orphan_indent.diag"),
    ),
    s2_case(
        "child_not_allowed",
        include_str!("../../../../fixtures/s2/script/diag/child_not_allowed.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/child_not_allowed.diag"),
    ),
    s2_case(
        "always_needs_window",
        include_str!("../../../../fixtures/s2/script/diag/always_needs_window.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/always_needs_window.diag"),
    ),
    s2_case(
        "empty_window",
        include_str!("../../../../fixtures/s2/script/diag/empty_window.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/empty_window.diag"),
    ),
    s2_case(
        "unit_not_ascii",
        include_str!("../../../../fixtures/s2/script/diag/unit_not_ascii.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/unit_not_ascii.diag"),
    ),
    s2_case(
        "unit_on_radix",
        include_str!("../../../../fixtures/s2/script/diag/unit_on_radix.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/unit_on_radix.diag"),
    ),
    s2_case(
        "escape_invalid",
        include_str!("../../../../fixtures/s2/script/diag/escape_invalid.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/escape_invalid.diag"),
    ),
    s2_case(
        "then_reserved",
        include_str!("../../../../fixtures/s2/script/diag/then_reserved.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/then_reserved.diag"),
    ),
    s2_case(
        "window_not_attached",
        include_str!("../../../../fixtures/s2/script/diag/window_not_attached.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/window_not_attached.diag"),
    ),
    s2_case(
        "never_needs_window",
        include_str!("../../../../fixtures/s2/script/diag/never_needs_window.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/never_needs_window.diag"),
    ),
    s2_case(
        "hold_needs_window",
        include_str!("../../../../fixtures/s2/script/diag/hold_needs_window.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/hold_needs_window.diag"),
    ),
    s2_case(
        "hold_not_allowed",
        include_str!("../../../../fixtures/s2/script/diag/hold_not_allowed.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/hold_not_allowed.diag"),
    ),
    s2_case(
        "empty_block",
        include_str!("../../../../fixtures/s2/script/diag/empty_block.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/empty_block.diag"),
    ),
    s2_case(
        "step_in_step",
        include_str!("../../../../fixtures/s2/script/diag/step_in_step.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/step_in_step.diag"),
    ),
    s2_case(
        "id_duplicate",
        include_str!("../../../../fixtures/s2/script/diag/id_duplicate.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/id_duplicate.diag"),
    ),
    s2_case(
        "depth_limit",
        include_str!("../../../../fixtures/s2/script/diag/depth_limit.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/depth_limit.diag"),
    ),
    // The two kinds of package FX-ASK1 (`hbs_script.md` 20), in their own folder.
    s2_case(
        "ask_in_window",
        include_str!("../../../../fixtures/s9/operator/diag/ask_in_window.hbt"),
        include_str!("../../../../fixtures/s9/operator/diag/ask_in_window.diag"),
    ),
    s2_case(
        "operator_in_window",
        include_str!("../../../../fixtures/s9/operator/diag/operator_in_window.hbt"),
        include_str!("../../../../fixtures/s9/operator/diag/operator_in_window.diag"),
    ),
    s2_case(
        "broken_head",
        include_str!("../../../../fixtures/s2/script/diag/broken_head.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/broken_head.diag"),
    ),
    s2_case(
        "number_forms",
        include_str!("../../../../fixtures/s2/script/diag/number_forms.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/number_forms.diag"),
    ),
    s2_case(
        "forms_all",
        include_str!("../../../../fixtures/s2/script/diag/forms_all.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/forms_all.diag"),
    ),
    s2_case(
        "keywords_as_names",
        include_str!("../../../../fixtures/s2/script/diag/keywords_as_names.hbt"),
        include_str!("../../../../fixtures/s2/script/diag/keywords_as_names.diag"),
    ),
];

const fn s2_case(name: &'static str, text: &'static str, diag: &'static str) -> DiagCase {
    DiagCase { name, text, diag }
}

/// The case of [`S2_DIAG_CASES`] with this name.
pub fn s2_diag_case(name: &str) -> DiagCase {
    match S2_DIAG_CASES.iter().find(|case| case.name == name) {
        Some(case) => *case,
        None => panic!(
            "hbs_script::fixtures::s2_diag_case: the diagnostic corpus of contract 22 has no case `{name}`"
        ),
    }
}

/// One quick-fix pair, `fixtures/s2/script/fix/<name>.hbt` and `<name>.fixed.hbt`: the text
/// has one diagnostic, and the patches of its fix turn the text into `fixed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixCase {
    pub name: &'static str,
    pub text: &'static str,
    pub fixed: &'static str,
}

/// One pair per kind that has a fix (`hbs_script.md` 24).
pub const FIX_CASES: [FixCase; 6] = [
    FixCase {
        name: "tab_in_indent",
        text: include_str!("../../../../fixtures/s2/script/fix/tab_in_indent.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/tab_in_indent.fixed.hbt"),
    },
    FixCase {
        name: "tab_in_line",
        text: include_str!("../../../../fixtures/s2/script/fix/tab_in_line.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/tab_in_line.fixed.hbt"),
    },
    FixCase {
        name: "space_not_ascii",
        text: include_str!("../../../../fixtures/s2/script/fix/space_not_ascii.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/space_not_ascii.fixed.hbt"),
    },
    FixCase {
        name: "quote_not_ascii",
        text: include_str!("../../../../fixtures/s2/script/fix/quote_not_ascii.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/quote_not_ascii.fixed.hbt"),
    },
    FixCase {
        name: "unit_not_ascii",
        text: include_str!("../../../../fixtures/s2/script/fix/unit_not_ascii.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/unit_not_ascii.fixed.hbt"),
    },
    FixCase {
        name: "window_not_attached",
        text: include_str!("../../../../fixtures/s2/script/fix/window_not_attached.hbt"),
        fixed: include_str!("../../../../fixtures/s2/script/fix/window_not_attached.fixed.hbt"),
    },
];

/// One format case, `fixtures/s2/script/fmt/<name>.hbt` and `<name>.fmt.hbt`: `formatted`
/// is the text in the standard form, or `None` when `format` refuses the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FmtCase {
    pub name: &'static str,
    pub text: &'static str,
    pub formatted: Option<&'static str>,
}

/// The format cases of `hbs_script.md` 25.
pub const FMT_CASES: [FmtCase; 5] = [
    FmtCase {
        name: "spacing",
        text: include_str!("../../../../fixtures/s2/script/fmt/spacing.hbt"),
        formatted: Some(include_str!(
            "../../../../fixtures/s2/script/fmt/spacing.fmt.hbt"
        )),
    },
    FmtCase {
        name: "indent4",
        text: include_str!("../../../../fixtures/s2/script/fmt/indent4.hbt"),
        formatted: Some(include_str!(
            "../../../../fixtures/s2/script/fmt/indent4.fmt.hbt"
        )),
    },
    FmtCase {
        name: "comments",
        text: include_str!("../../../../fixtures/s2/script/fmt/comments.hbt"),
        formatted: Some(include_str!(
            "../../../../fixtures/s2/script/fmt/comments.fmt.hbt"
        )),
    },
    FmtCase {
        name: "standard",
        text: include_str!("../../../../fixtures/s2/script/fmt/standard.hbt"),
        formatted: Some(include_str!(
            "../../../../fixtures/s2/script/fmt/standard.fmt.hbt"
        )),
    },
    FmtCase {
        name: "refused",
        text: include_str!("../../../../fixtures/s2/script/fmt/refused.hbt"),
        formatted: None,
    },
];

// Documents of the five files: LF text without byte order mark.

pub fn document_s1_boot() -> TextDocument {
    document_lf(TEXT_S1_BOOT)
}

pub fn document_s2_flash() -> TextDocument {
    document_lf(TEXT_S2_FLASH)
}

pub fn document_s3_cycle() -> TextDocument {
    document_lf(TEXT_S3_CYCLE)
}

pub fn document_boot() -> TextDocument {
    document_lf(TEXT_BOOT)
}

pub fn document_power() -> TextDocument {
    document_lf(TEXT_POWER)
}

// Digests of the five files, as `fixtures/s2/digests/tests.txt` lists them.

pub fn digest_s1_boot() -> Digest {
    digest(
        "digest_s1_boot",
        "sha256:5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
    )
}

pub fn digest_s2_flash() -> Digest {
    digest(
        "digest_s2_flash",
        "sha256:1967975938b96bf8a0a7566fa8b15d3a6c1d10886d743799b83cb093aa96badd",
    )
}

pub fn digest_s3_cycle() -> Digest {
    digest(
        "digest_s3_cycle",
        "sha256:c83b197dfa41e4538a6755d46a8a5a022306f69439789cc70607e178572c6be5",
    )
}

pub fn digest_boot() -> Digest {
    digest(
        "digest_boot",
        "sha256:5feb25b5f3bba3c4e36b74b1aae6078426def4a4311ebb272f02ee9637175ec3",
    )
}

pub fn digest_power() -> Digest {
    digest(
        "digest_power",
        "sha256:fc840d1c616d6bcd22ada52f3db60d1fc23cfe12eafe75e4e9f3c3bb0fadc737",
    )
}

pub(super) fn digest(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_script::fixtures::{fixture}: `{text}` is not a digest"),
    }
}

fn name(fixture: &str, text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => panic!("hbs_script::fixtures::{fixture}: `{text}` is not a name"),
    }
}

// Scripts of the five files: what `parse` must give once it reads the whole grammar.

/// `ROLE.set voltage=$dut.rail.vbat.nominal limit=2A`, as S1 to S3 and design 14 write it.
pub(super) fn set_from_rail(b: &ScriptBuilder, line: usize, role: &str) -> Node {
    b.action(
        line,
        role,
        "set",
        vec![
            (
                "voltage",
                dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
            ),
            ("limit", quantity("2A", 2, 0, "A")),
        ],
        Vec::new(),
    )
}

/// `ROLE.VERB` without arguments and without lines under it.
pub(super) fn plain(b: &ScriptBuilder, line: usize, role: &str, verb: &str) -> Node {
    b.action(line, role, verb, Vec::new(), Vec::new())
}

/// `expect uart.line contains $dut.var.boot_banner`.
fn banner(b: &ScriptBuilder, line: usize) -> Node {
    b.expect_judge(
        line,
        reading(&["uart", "line"], Vec::new()),
        contains(dut("$dut.var.boot_banner", &["var", "boot_banner"])),
        None,
    )
}

/// `expect main.current in 0.1 A .. 0.5 A for 200 ms`.
fn current_held(b: &ScriptBuilder, line: usize) -> Node {
    b.expect_judge(
        line,
        reading(&["main", "current"], Vec::new()),
        in_range(quantity("0.1 A", 1, 1, "A"), quantity("0.5 A", 5, 1, "A")),
        Some(quantity("200 ms", 200, 0, "ms")),
    )
}

/// `wait until probe.var name="boot_state" == 3 timeout 5 s`.
fn boot_state(b: &ScriptBuilder, line: usize) -> Node {
    b.wait_until(
        line,
        reading(
            &["probe", "var"],
            vec![("name", text("\"boot_state\"", "boot_state"))],
        ),
        compare(CompareOp::Eq, number("3", 3, 0)),
        quantity("5 s", 5, 0, "s"),
    )
}

/// `expect probe.read32 addr=0x20000000 == 0xCAFE0001`.
fn marker(b: &ScriptBuilder, line: usize) -> Node {
    b.expect_judge(
        line,
        reading(
            &["probe", "read32"],
            vec![("addr", integer("0x20000000", 0x2000_0000, Radix::Hex))],
        ),
        compare(
            CompareOp::Eq,
            integer("0xCAFE0001", 0xCAFE_0001, Radix::Hex),
        ),
        None,
    )
}

/// The type word `supply` of a role parameter, as written.
fn type_word(fixture: &str, word: &str) -> ParamType {
    ParamType::Word(name(fixture, word))
}

pub fn script_s1_boot() -> Script {
    let document = document_s1_boot();
    let b = ScriptBuilder::new("script_s1_boot", &document);
    let nodes = vec![
        b.uses(2, "supply", "main", &[]),
        b.uses(3, "relay", "ign", &[]),
        b.uses(4, "console", "uart", &[]),
        b.test(
            6,
            "Power-on boot check",
            vec![
                b.about(
                    7,
                    "전원을 넣고 점화 릴레이를 닫은 뒤 3초 안에 부팅 배너와 소비 전류를 확인한다",
                ),
                b.tags(8, &["smoke", "power"]),
                b.step(
                    10,
                    Some("Apply power"),
                    vec![set_from_rail(&b, 11, "main"), plain(&b, 12, "main", "on")],
                ),
                b.step(
                    14,
                    Some("Ignition on, DUT boots"),
                    vec![b.action(
                        15,
                        "ign",
                        "close",
                        Vec::new(),
                        vec![b.within(
                            16,
                            quantity("3 s", 3, 0, "s"),
                            vec![banner(&b, 17), current_held(&b, 18)],
                        )],
                    )],
                ),
                b.teardown(
                    20,
                    vec![plain(&b, 21, "ign", "open"), plain(&b, 22, "main", "off")],
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_s2_flash() -> Script {
    let document = document_s2_flash();
    let b = ScriptBuilder::new("script_s2_flash", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "debugger", "probe", &[]),
        b.test(
            4,
            "Flash and run",
            vec![
                b.about(
                    5,
                    "디버거로 이미지를 내려받아 실행하고 부팅 완료와 메모리 표식을 확인한다",
                ),
                b.tags(6, &["flash", "debugger"]),
                b.setup(
                    8,
                    vec![
                        set_from_rail(&b, 9, "main"),
                        plain(&b, 10, "main", "on"),
                        plain(&b, 11, "probe", "connect"),
                    ],
                ),
                b.step(
                    13,
                    Some("Download and start"),
                    vec![
                        b.action(
                            14,
                            "probe",
                            "load",
                            vec![("image", dut("$dut.image.app", &["image", "app"]))],
                            Vec::new(),
                        ),
                        plain(&b, 15, "probe", "go"),
                        boot_state(&b, 16),
                    ],
                ),
                b.step(18, Some("Check the marker"), vec![marker(&b, 19)]),
                b.teardown(
                    21,
                    vec![plain(&b, 22, "probe", "halt"), plain(&b, 23, "main", "off")],
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_s3_cycle() -> Script {
    let document = document_s3_cycle();
    let b = ScriptBuilder::new("script_s3_cycle", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "can", "bus", &[]),
        b.group(
            4,
            "power_cycle",
            vec![
                b.about(5, "전원을 끄고 off_time 뒤에 다시 켠다"),
                b.param(
                    6,
                    "psu",
                    type_word("script_s3_cycle", "supply"),
                    None,
                    None,
                    Vec::new(),
                ),
                b.param(
                    7,
                    "off_time",
                    type_word("script_s3_cycle", "duration"),
                    Some((quantity("10 ms", 10, 0, "ms"), quantity("60 s", 60, 0, "s"))),
                    None,
                    Vec::new(),
                ),
                plain(&b, 8, "psu", "off"),
                b.wait(9, reference("$off_time", "off_time", None)),
                plain(&b, 10, "psu", "on"),
            ],
        ),
        b.test(
            12,
            "Power-cycle regression",
            vec![
                b.about(
                    13,
                    "전원을 껐다 켠 뒤 500 ms 안에 CAN 0x123 메시지가 다시 나오는지 확인한다",
                ),
                b.tags(14, &["regression", "can"]),
                b.duts(15, &["ecu_a", "ecu_b"]),
                b.setup(
                    17,
                    vec![
                        set_from_rail(&b, 18, "main"),
                        plain(&b, 19, "main", "on"),
                        b.start(20, "bus", "log", Vec::new(), "trace", Vec::new()),
                    ],
                ),
                b.for_each(
                    22,
                    "off_time",
                    vec![
                        quantity("100 ms", 100, 0, "ms"),
                        quantity("1 s", 1, 0, "s"),
                        quantity("5 s", 5, 0, "s"),
                    ],
                    vec![b.step(
                        23,
                        Some("Power cycle and bus recovery"),
                        vec![b.call(
                            24,
                            "power_cycle",
                            None,
                            vec![
                                ("psu", word("main")),
                                ("off_time", reference("$off_time", "off_time", None)),
                            ],
                            vec![b.within(
                                25,
                                quantity("500 ms", 500, 0, "ms"),
                                vec![b.expect_judge(
                                    26,
                                    reading(
                                        &["bus", "frame"],
                                        vec![("id", integer("0x123", 0x123, Radix::Hex))],
                                    ),
                                    occurs(),
                                    None,
                                )],
                            )],
                        )],
                    )],
                ),
                b.teardown(
                    28,
                    vec![
                        b.stop(29, "trace"),
                        b.attach(30, "trace"),
                        plain(&b, 31, "main", "off"),
                    ],
                ),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_boot() -> Script {
    let document = document_boot();
    let b = ScriptBuilder::new("script_boot", &document);
    let nodes = vec![
        b.import(1, "'../commands/power.hbt'", "../commands/power.hbt"),
        b.uses(2, "supply", "main", &[]),
        b.uses(3, "relay", "ign", &[]),
        b.uses(4, "debugger", "probe", &[]),
        b.uses(5, "console", "uart", &[]),
        b.setup(
            7,
            vec![
                b.call(
                    8,
                    "power_up",
                    None,
                    vec![
                        ("psu", word("main")),
                        ("sw", word("ign")),
                        ("limit", quantity("2A", 2, 0, "A")),
                    ],
                    Vec::new(),
                ),
                plain(&b, 9, "probe", "connect"),
                b.action(
                    10,
                    "probe",
                    "load",
                    vec![("image", dut("$dut.image.app", &["image", "app"]))],
                    Vec::new(),
                ),
            ],
        ),
        b.teardown(
            12,
            vec![
                plain(&b, 13, "probe", "halt"),
                plain(&b, 14, "ign", "open"),
                plain(&b, 15, "main", "off"),
            ],
        ),
        b.test(
            17,
            "Boot banner and current",
            vec![
                b.about(
                    18,
                    "실행을 시작한 뒤 3초 안에 부팅 메시지와 소비 전류를 확인한다",
                ),
                b.duts(19, &["ecu_a", "ecu_b"]),
                b.step(
                    21,
                    Some("Start the target"),
                    vec![
                        b.action(
                            22,
                            "probe",
                            "reset",
                            vec![("mode", word("halt"))],
                            Vec::new(),
                        ),
                        b.action(
                            23,
                            "probe",
                            "go",
                            Vec::new(),
                            vec![b.within(
                                24,
                                quantity("3 s", 3, 0, "s"),
                                vec![banner(&b, 25), current_held(&b, 26)],
                            )],
                        ),
                    ],
                ),
            ],
        ),
        b.test(
            28,
            "Marker in RAM",
            vec![
                b.about(29, "부팅 뒤 메모리 표식을 확인한다"),
                boot_state(&b, 30),
                marker(&b, 31),
            ],
        ),
    ];
    b.finish(nodes, Some(2))
}

pub fn script_power() -> Script {
    let document = document_power();
    let b = ScriptBuilder::new("script_power", &document);
    let nodes = vec![b.group(
        1,
        "power_up",
        vec![
            b.about(
                2,
                "정격 전압과 전류 제한을 걸고 출력을 켠 뒤 점화 릴레이를 닫는다",
            ),
            b.param(
                3,
                "psu",
                type_word("script_power", "supply"),
                None,
                None,
                Vec::new(),
            ),
            b.param(
                4,
                "sw",
                type_word("script_power", "relay"),
                None,
                None,
                Vec::new(),
            ),
            b.param(
                5,
                "limit",
                type_word("script_power", "current"),
                None,
                Some(quantity("2 A", 2, 0, "A")),
                Vec::new(),
            ),
            b.action(
                6,
                "psu",
                "set",
                vec![
                    (
                        "voltage",
                        dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
                    ),
                    ("limit", reference("$limit", "limit", None)),
                ],
                Vec::new(),
            ),
            plain(&b, 7, "psu", "on"),
            plain(&b, 8, "sw", "close"),
        ],
    )];
    b.finish(nodes, Some(2))
}
