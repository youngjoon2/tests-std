//! The data files of contract 22 other than the diagnostic corpus: the scenario files S1 to
//! S3 and the example files of design 14 against the design texts, their digest file, the
//! byte cases, the error corpus, and the quick-fix and format pairs. Each test holds the byte
//! properties the description document (`docs/interfaces/hbs_script.md`, section 27) states
//! for its file.

use hbs_schema::Digest;
use hbs_script::fixtures::{
    FIX_CASES, FMT_CASES, TEXT_ARGS_AND_IN_LINES, TEXT_BOOT, TEXT_DIGESTS_TESTS_S2,
    TEXT_ERRORS_BOOT, TEXT_ERRORS_CYCLE, TEXT_FULL_BOM_CRLF, TEXT_POWER, TEXT_S1_BOOT,
    TEXT_S2_FLASH, TEXT_S3_CYCLE, digest_boot, digest_power, digest_s1_boot, digest_s2_flash,
    digest_s3_cycle,
};

use crate::support::lines;

/// Design 6, the chapter that prints S1 to S3, the examples of 6.8 and the listing of 6.9.
const DESIGN_6: &str = include_str!("../../../../docs/design/06-script-format.md");
/// Design 14, the chapter that prints the example test and the user command.
const DESIGN_14: &str = include_str!("../../../../docs/design/14-example.md");

/// Each file with its id, its path, its number of lines (counted by hand) and the chapter that
/// prints it.
const FILES: [(&str, &str, &str, usize, &str); 5] = [
    (
        "s1_boot",
        TEXT_S1_BOOT,
        "fixtures/s2/example/tests/s1_boot.hbt",
        22,
        DESIGN_6,
    ),
    (
        "s2_flash",
        TEXT_S2_FLASH,
        "fixtures/s2/example/tests/s2_flash.hbt",
        23,
        DESIGN_6,
    ),
    (
        "s3_cycle",
        TEXT_S3_CYCLE,
        "fixtures/s2/example/tests/s3_cycle.hbt",
        31,
        DESIGN_6,
    ),
    (
        "boot",
        TEXT_BOOT,
        "fixtures/s2/example/tests/boot.hbt",
        31,
        DESIGN_14,
    ),
    (
        "power",
        TEXT_POWER,
        "fixtures/s2/example/commands/power.hbt",
        8,
        DESIGN_14,
    ),
];

/// The file is one code block of its chapter, byte for byte, with the line feed that ends its
/// last line: the block opens with a fence line and the fence follows the last line.
#[test]
fn every_file_is_a_code_block_of_its_design_chapter_byte_for_byte() {
    for (id, text, _, _, design) in FILES {
        let block = format!("```\n{text}```\n");
        assert_eq!(design.matches(&block).count(), 1, "{id}");
    }
}

#[test]
fn every_file_is_lf_text_without_byte_order_mark_that_ends_with_one_line_feed() {
    for (id, text, _, count, _) in FILES {
        assert!(!text.starts_with('\u{feff}'), "{id}: byte order mark");
        assert!(!text.contains('\r'), "{id}: carriage return");
        assert!(!text.contains('\t'), "{id}: tab");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{id}");
        assert_eq!(lines(text).len(), count, "{id}");
    }
}

/// The scenarios open with their `uses` lines (S1 after its comment line), design 14's test
/// with its `import` line, and the user command with its `group` line.
#[test]
fn every_file_starts_with_the_line_the_design_prints_first() {
    let first: Vec<&str> = FILES.iter().map(|(_, text, ..)| lines(text)[0]).collect();
    assert_eq!(
        first,
        [
            "# boot.hbt -- 역할 이름만 쓴다. 실제 장비와 포트는 벤치 파일에서 연결한다.",
            "uses supply main",
            "uses supply main",
            "import '../commands/power.hbt'",
            "group power_up",
        ]
    );
}

#[test]
fn the_digest_file_lists_the_five_files_with_the_digests_of_the_fixtures() {
    let fixtures = [
        digest_s1_boot(),
        digest_s2_flash(),
        digest_s3_cycle(),
        digest_boot(),
        digest_power(),
    ];
    assert!(!TEXT_DIGESTS_TESTS_S2.contains('\r'));
    assert!(TEXT_DIGESTS_TESTS_S2.ends_with('\n'));
    let listed = lines(TEXT_DIGESTS_TESTS_S2);
    assert_eq!(listed[0], "hbs-digests 1");
    assert_eq!(listed.len(), 1 + FILES.len());
    for (line, ((id, _, path, _, _), fixture)) in
        listed[1..].iter().zip(FILES.iter().zip(&fixtures))
    {
        let (digest, written_path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
        assert_eq!(written_path, *path, "{id}");
        assert_eq!(Digest::new(digest).as_ref(), Some(fixture), "{id}");
    }
    for (index, digest) in fixtures.iter().enumerate() {
        assert!(!fixtures[index + 1..].contains(digest), "{index}");
    }
}

/// `full_bom_crlf`: the byte order mark, then the text of S3 with CRLF at the end of every
/// line.
#[test]
fn full_bom_crlf_is_s3_with_a_byte_order_mark_and_crlf_lines() {
    let Some(body) = TEXT_FULL_BOM_CRLF.strip_prefix('\u{feff}') else {
        panic!("full_bom_crlf does not start with a byte order mark");
    };
    assert_eq!(body.matches("\r\n").count(), 31);
    assert_eq!(body.matches('\n').count(), 31);
    assert_eq!(body.replace("\r\n", "\n"), TEXT_S3_CYCLE);
    assert_eq!(TEXT_FULL_BOM_CRLF.len(), 3 + TEXT_S3_CYCLE.len() + 31);
}

/// `args_and_in_lines`: the two examples of design 6.8 in a file with two `uses` lines and a
/// test line; lines 3, 6, .. 21 end with CRLF, the others with LF.
#[test]
fn args_and_in_lines_is_the_two_examples_of_design_6_8_with_mixed_endings() {
    assert!(!TEXT_ARGS_AND_IN_LINES.starts_with('\u{feff}'));
    let raw = lines(TEXT_ARGS_AND_IN_LINES);
    assert_eq!(raw.len(), 21);
    for (index, line) in raw.iter().enumerate() {
        let number = index + 1;
        assert_eq!(line.ends_with('\r'), number % 3 == 0, "line {number}");
    }
    let plain: Vec<&str> = raw.iter().map(|line| line.trim_end_matches('\r')).collect();
    let group = plain[3..10].join("\n");
    let items = plain[12..21].join("\n");
    assert!(
        DESIGN_6.contains(&format!("```\n{group}\n```")),
        "the group example"
    );
    assert!(
        DESIGN_6.contains(&format!("  ```\n{items}\n  ```")),
        "the bus and loop example"
    );
    assert_eq!(
        [plain[0], plain[1], plain[2], plain[10], plain[11]],
        [
            "uses supply main",
            "uses can bus",
            "",
            "",
            "test Argument lines and in lines"
        ]
    );
    assert_eq!(TEXT_ARGS_AND_IN_LINES.len(), 549);
}

/// The error corpus: LF text without byte order mark, with the forms the listing of design
/// 6.9 names on the lines the description document gives.
#[test]
fn the_error_corpus_holds_the_mistakes_of_design_6_9() {
    for text in [TEXT_ERRORS_BOOT, TEXT_ERRORS_CYCLE] {
        assert!(!text.starts_with('\u{feff}') && !text.contains('\r') && text.ends_with('\n'));
    }
    let boot = lines(TEXT_ERRORS_BOOT);
    assert_eq!(boot.len(), 21);
    assert_eq!(boot[5], "uses acme.chamber box");
    assert_eq!(boot[9], "    main.set voltage=12V limit=2");
    assert_eq!(boot[11], "  expect uart.line contains $dut.var.boot_banner");
    assert_eq!(boot[12], "  wait 300 Ms");
    assert_eq!(boot[13], "  main.set\tvoltage=12V limit=2A");
    assert_eq!((boot[14], boot[15]), ("  ign.close", "  within 3 s"));
    assert_eq!(boot[16], "    expect main.current in 0.1 A .. 0.5 A");
    assert_eq!(
        (boot[18], boot[19]),
        (
            "    # within 1 s",
            "      expect uart.line contains \"READY\""
        )
    );
    assert_eq!(boot[20], "  probe.load image=\"scripts\\reset.cmm\"");
    assert_eq!(TEXT_ERRORS_BOOT.matches('\t').count(), 1);
    let cycle = lines(TEXT_ERRORS_CYCLE);
    assert_eq!(cycle.len(), 10);
    assert_eq!(cycle[5], "  duts ecu_a ecu_b");
    assert_eq!(cycle[9], "      expect bus.frame id=$dut.var.alive_id");
}

/// Each pair differs exactly as its fix says (section 24): the `fixed` text is the input with
/// the replacements of that kind, written here by hand.
#[test]
fn every_fix_pair_differs_by_the_replacements_of_its_fix() {
    let names: Vec<&str> = FIX_CASES.iter().map(|case| case.name).collect();
    assert_eq!(
        names,
        [
            "tab_in_indent",
            "tab_in_line",
            "space_not_ascii",
            "quote_not_ascii",
            "unit_not_ascii",
            "window_not_attached",
        ]
    );
    for case in FIX_CASES {
        assert!(
            !case.text.contains('\r') && !case.fixed.contains('\r'),
            "{}",
            case.name
        );
        assert_ne!(case.text, case.fixed, "{}", case.name);
        let expected = match case.name {
            // Every tab at the head of a line becomes one unit of the file: two spaces.
            "tab_in_indent" => lines(case.text)
                .iter()
                .map(|line| {
                    let tabs = line.len() - line.trim_start_matches('\t').len();
                    format!("{}{}\n", "  ".repeat(tabs), &line[tabs..])
                })
                .collect::<String>(),
            // The tabs of line 5 outside its comment; the title and the comment keep theirs.
            "tab_in_line" => {
                case.text
                    .replacen("set\tvoltage=12V\tlimit", "set voltage=12V limit", 1)
            }
            "space_not_ascii" => case.text.replacen(
                "set\u{a0}voltage=12V\u{3000}limit",
                "set voltage=12V limit",
                1,
            ),
            "quote_not_ascii" => {
                case.text
                    .replacen("text=\u{201c}BOOT\u{201d}", "text=\"BOOT\"", 1)
            }
            "unit_not_ascii" => case.text.replacen("500\u{b5}A", "500uA", 1),
            // The `within` block, lines 6 and 7, one unit deeper.
            "window_not_attached" => lines(case.text)
                .iter()
                .enumerate()
                .map(|(index, line)| {
                    let deeper = if (5..7).contains(&index) { "  " } else { "" };
                    format!("{deeper}{line}\n")
                })
                .collect::<String>(),
            other => panic!("no replacement was written for `{other}`"),
        };
        assert_eq!(case.fixed, expected, "{}", case.name);
    }
}

/// Each format pair keeps the lines that `format` does not touch (section 25): blank lines,
/// comment lines' text, titles, and the run of spaces before a trailing comment. The
/// formatted code has one space between tokens and two spaces per level.
#[test]
fn every_format_pair_keeps_what_the_standard_form_does_not_touch() {
    let names: Vec<&str> = FMT_CASES.iter().map(|case| case.name).collect();
    assert_eq!(
        names,
        ["spacing", "indent4", "comments", "standard", "refused"]
    );
    for case in FMT_CASES {
        assert!(!case.text.contains('\r'), "{}", case.name);
        let Some(formatted) = case.formatted else {
            assert_eq!(case.name, "refused");
            assert!(
                lines(case.text)
                    .iter()
                    .any(|line| line.starts_with("tset "))
            );
            continue;
        };
        let before = lines(case.text);
        let after = lines(formatted);
        assert_eq!(before.len(), after.len(), "{}", case.name);
        for (old, new) in before.iter().zip(&after) {
            let old_rest = old.trim_start_matches(' ');
            let new_rest = new.trim_start_matches(' ');
            let indent = new.len() - new_rest.len();
            assert_eq!(indent % 2, 0, "{}: `{new}`", case.name);
            if old_rest.is_empty() || old_rest.starts_with('#') || is_title_line(old_rest) {
                assert_eq!(old_rest, new_rest, "{}", case.name);
                continue;
            }
            let (code, comment) = split_comment(new_rest);
            assert!(!code.contains("  "), "{}: `{new}`", case.name);
            assert!(!code.ends_with(' '), "{}: `{new}`", case.name);
            assert_eq!(comment, split_comment(old_rest).1, "{}", case.name);
        }
    }
    let standard = FMT_CASES[3];
    assert_eq!(standard.formatted, Some(standard.text));
}

fn is_title_line(rest: &str) -> bool {
    ["test ", "about ", "step "]
        .iter()
        .any(|keyword| rest.starts_with(keyword))
}

/// The code of a line and its trailing comment with the spaces before it: the comment starts
/// at the first ` #` (the format cases hold no `#` inside a token or a quote).
fn split_comment(rest: &str) -> (&str, &str) {
    match rest.find(" #") {
        Some(at) => {
            let code = rest[..at].trim_end_matches(' ');
            (code, &rest[code.len()..])
        }
        None => (rest, ""),
    }
}
